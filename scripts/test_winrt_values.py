"""Mutation and coverage checks for the reviewed WinRT value compiler."""
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import patch

api = runpy.run_path(str(Path(__file__).with_name("winrt_values.py")))
read_methods = api["read_methods"]
check_projection = api["check_projection"]
render_native = api["render_native"]


class RuntimeValues(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.methods = read_methods()
        cls.by_name = {(m.owner, m.name): m for m in cls.methods}

    def test_native_scope(self):
        methods = [m for m in self.methods if m.path in api["VALUES"]]
        self.assertEqual(len(methods), 544)
        for method in methods:
            rust = render_native(method)
            self.assertIn(f"{method.target}(", rust)
            self.assertIn(".expect(", rust)
            self.assertIn("assert!(", rust)
        check_projection(self.methods)

    def test_sdk_cross_checks_detect_invalid_success_values(self):
        for key, old, new in [
            (("Colors", "DarkSeaGreen"), "B@ == 143", "B@ == 139"),
            (("Colors", "Transparent"), "A@ == 0", "A@ == 255"),
            (("CurrencyIdentifiers", "SEK"), "83, 69, 75", "83, 69, 78"),
            (("GattProtocolError", "ReadNotPermitted"), "== 2", "== 3"),
        ]:
            with self.subTest(key=key):
                m = self.by_name[key]
                mutant = m._replace(clause=m.clause.replace(old, new))
                self.assertNotEqual(mutant, m)
                with self.assertRaisesRegex(ValueError, m.target):
                    check_projection([mutant if row == m else row for row in self.methods])

    def test_unrecognized_branch_and_missing_method_are_fatal(self):
        method = self.by_name["FontWeights", "Thin"]
        for condition in ["true", method.clause.replace("failed(e)", "true"),
                          method.clause.replace("v.Weight@ == 100", "v.Weight@ >= 0")]:
            with self.subTest(condition=condition), self.assertRaises(ValueError):
                render_native(method._replace(clause=condition))
        with self.assertRaisesRegex(ValueError, "FontWeights"):
            check_projection([m for m in self.methods if m != method])

    def test_extra_preconditions_or_duplicate_declarations_are_fatal(self):
        relative = "UI/Text/font_weights.rs"
        text = (api["SPECS"] / relative).read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / relative
            path.parent.mkdir(parents=True)
            for modified in [
                text.replace("#[ensures(", "#[requires(false)]\n        #[ensures(", 1),
                text.replace("fn Thin(", "fn Black("),
            ]:
                path.write_text(modified, encoding="utf-8")
                with self.assertRaises(ValueError):
                    read_methods(Path(tmp))

    def test_protocol_and_host_are_distinct(self):
        m = self.by_name[("GattProtocolError", "UnsupportedGroupType")]
        with patch.dict("os.environ", {"WC_WINDOWS_BUILD": ""}):
            self.assertIn("assert!(v == 15 || v == 16,", render_native(m))
        for build in ["20348", "26100"]:
            with patch.dict("os.environ", {"WC_WINDOWS_BUILD": build}):
                self.assertIn("assert!((v == 15 || v == 16) && v == 15,", render_native(m))
        for wrong in ["v@ == 16", "v@ == 15", "v@ == 15 || v@ == 17"]:
            with self.assertRaises(ValueError):
                render_native(m._replace(clause=m.clause.replace("v@ == 15 || v@ == 16", wrong)))

    def test_assigned_uuid_and_dynamic_conversions(self):
        static = render_native(self.by_name["GattCharacteristicUuids", "HeartRateMeasurement"])
        self.assertIn("0x2A37 as u128", static)
        self.assertIn("0x0000_1000_8000_0080_5f9b_34fb", static)
        conversion = self.by_name["BluetoothUuidHelper", "FromShortId"]
        self.assertIn("u32::MAX", render_native(conversion))
        with self.assertRaises(ValueError):
            render_native(conversion._replace(clause=conversion.clause.replace("shortid@", "0x0000")))

    def test_failed_json_parse_does_not_constrain_the_output_slot(self):
        for owner in ["JsonValue", "JsonArray", "JsonObject"]:
            clause = self.by_name[owner, "TryParse"].clause
            valid, invalid = clause.split("Ok(false) =>")
            self.assertIn("Ok(true)", valid)
            self.assertIn("match ^out", valid)
            self.assertIn("None => false", valid)
            self.assertNotIn("out", invalid)
            self.assertIn("units(*input)", invalid)
        self.assertIn("!simple_literal", self.by_name["JsonValue", "TryParse"].clause)

    def test_ui_automation_requires_a_typed_observation(self):
        getters = [m for m in self.methods if m.domain]
        self.assertEqual(len(getters), 3)
        for getter in getters:
            with self.subTest(method=getter.target):
                self.assertEqual(getter.result, "bool")
                self.assertIn("Some(result)", getter.clause)
                self.assertIn("!= None", getter.domain)
                self.assertNotIn(getter.path, api["VALUES"])
                self.assertIn("-> bool", api["probe"](getter, 0))
                for mutant in (getter._replace(domain="true"), getter._replace(clause="true")):
                    with self.assertRaisesRegex(ValueError, getter.target):
                        check_projection([mutant if m == getter else m for m in self.methods])
        with self.assertRaisesRegex(ValueError, "UI Automation"):
            check_projection([m for m in self.methods if m != getters[0]])

    def test_ui_automation_host_policy_and_absence_are_distinct(self):
        package, _ = runpy.run_path(str(api["ROOT"] / "scripts/check-bindings.py"))["packages"]()
        root = Path(package["manifest_path"]).parent / "src/Windows"
        model = (api["ROOT"] / "specs/src/models/uiautomation.rs").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as tmp:
            fixture = Path(tmp) / "model.rs"
            for old, new in (("Container) => Some(true)", "Container) => Some(false)"),
                             ("NoComRequirement) => Some(false)", "NoComRequirement) => Some(true)"),
                             ("None => None", "None => Some(false)")):
                with self.subTest(term=old):
                    fixture.write_text(model.replace(old, new), encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "interpretation drift"):
                        api["check_automation"](root, self.methods, fixture)


if __name__ == "__main__":
    unittest.main()
