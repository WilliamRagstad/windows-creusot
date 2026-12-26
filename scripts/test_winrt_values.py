"""Mutation and coverage checks for the reviewed WinRT value compiler."""
import json
from pathlib import Path
import runpy
import subprocess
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


    def test_plan_is_offline_and_disjoint(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "nested/winrt.json"
            with patch("sys.argv", ["winrt_values.py", "--plan", str(path)]), \
                 patch("subprocess.run", side_effect=AssertionError("unexpected process")):
                api["main"]()
            plan = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(plan["schema"], 1)
        self.assertEqual(len(plan["ids"]), 921)
        self.assertEqual(len(plan["optional"]), 31)
        self.assertEqual(len(set(plan["ids"] + plan["optional"])), 952)
        rows = api["adapters"](self.methods)
        self.assertEqual({row.target for row in rows.values() if row.kind == "contract"},
                         {m.target for m in self.methods if m.path in api["VALUES"] or m.path == api["ML"]})
        self.assertEqual(set(plan["optional"]), {m.target for m in self.methods if m.path == api["ML"]})
        for method in self.methods:
            self.assertEqual(method.target in plan["ids"], not method.domain and method.path != api["ML"])
        self.assertEqual(sum(name.startswith("windows::core::") for name in plan["ids"]), 14)
        self.assertEqual(sum(name.startswith("windows::Data::Json::") for name in plan["ids"]), 83)
        self.assertNotIn("windows::Storage::Streams::RandomAccessStreamReference::CreateFromFile",
                         plan["ids"])

    def test_extra_or_missing_fixture_is_rejected(self):
        for file, old, new in [
            ("scenarios.rs", "call!(JsonArray::GetMany", "call!(JsonArray::GetUnknown"),
            ("properties.rs", "CreateUInt8Array,", "CreateUInt32Array,"),
            ("streams.rs", "transfer!(IDataWriter, IDataReader);", ""),
            ("bridges.rs", "bridge!(HSTRING::from_str,", "bridge!(HSTRING::from_string,"),
        ]:
            def fixture(name):
                original = api["fixture"](name)
                return original.replace(old, new) if name == file else original
            with self.subTest(file=file), patch.dict(api["adapters"].__globals__, fixture=fixture):
                with self.assertRaisesRegex(ValueError, "drift"):
                    api["adapters"](self.methods)

    def test_ml_compiler_rejects_weakened_clauses_and_compiles_mutant(self):
        getter = self.by_name["TensorDouble", "TensorKind"]
        render = api["render_ml"]
        for clause in ["true", getter.clause.replace("failed(e)", "true"),
                       getter.clause.replace(" == ", " != "),
                       getter.clause.replace("TensorKind::Double", "LearningModelFeatureKind::Tensor")]:
            with self.assertRaises(ValueError):
                render(getter._replace(clause=clause))
        original = render(getter)
        self.assertIn('observed("TensorDouble::TensorKind");', original)
        self.assertIn("assert!(v == TensorKind::Double,", original)
        altered = getter._replace(clause=getter.clause.replace("Double", "Float"))
        self.assertIn("assert!(v == TensorKind::Float,", render(altered))
        cases = api["learning_cases"](self.methods)
        self.assertEqual(cases.count("unavailable("), 31)
        self.assertEqual(cases.count("observed("), 31)
        self.assertIn("match TensorDouble::Create()", cases)
        self.assertIn("match sequence_descriptor()", cases)

    def test_trace_counts_calls_and_separates_setup_failure(self):
        rows = api["adapters"](self.methods)
        subset = {key: rows[key] for key in ["JsonValue::TryParse", "Colors::Red", "TensorDouble::Kind"]}
        trace = "WINRT\tJsonValue::TryParse\nWINRT\tColors::Red\nWINRT\tJsonValue::TryParse\n"
        skip = "UNAVAILABLE\tTensorDouble::Kind\tWinML fixture HRESULT 0x80040154\n"
        called = "WINRT\tTensorDouble::Kind\n"
        result = api["evidence"](subset, trace + skip)
        self.assertEqual(result["observations"], [
            {"id": "windows::UI::Colors::Red", "kind": "contract", "calls": 1},
            {"id": "windows::Data::Json::JsonValue::TryParse", "kind": "scenario", "calls": 2},
        ])
        self.assertEqual(result["skipped"], [
            {"id": "windows::AI::MachineLearning::TensorDouble::Kind",
             "reason": "WinML fixture HRESULT 0x80040154"},
        ])
        self.assertFalse(api["evidence"](subset, trace + called)["skipped"])
        for invalid in [trace, skip, trace + skip * 2, trace + skip + called,
                        trace + "WINRT\tUnknown::Red\n" + called,
                        trace + "WINRT\tTensorDouble::Kind\t1000\n",
                        trace + skip.replace("0x80040154", "0x00000000"),
                        trace + skip.replace("0x80040154", ""),
                        trace + skip.replace("TensorDouble::Kind", "Colors::Red") + called]:
            with self.subTest(trace=invalid), self.assertRaises(ValueError):
                api["evidence"](subset, invalid)

    def test_negative_control_requires_a_specific_failed_check(self):
        mutant = api["negative_control"](self.methods)
        self.assertIn("windows::UI::Colors::Transparent()", mutant)
        self.assertIn("v.A == 255", mutant)
        self.assertIn("v.A == 0", render_native(self.by_name["Colors", "Transparent"]))
        subset = {"Colors::Red": api["adapters"](self.methods)["Colors::Red"]}
        passed = subprocess.CompletedProcess([], 0, stdout="WINRT\tColors::Red\n")
        marker = b"windows::UI::Colors::Transparent returned"
        for code, error in [(0, marker), (1, b"failed to build"), (1, b"activation failed")]:
            control = subprocess.CompletedProcess([], code, stderr=error)
            with patch("subprocess.run", side_effect=[passed, control]), self.assertRaises(ValueError):
                api["exercise"](Path("."), subset)
        control = subprocess.CompletedProcess([], 101, stderr=marker)
        with patch("subprocess.run", side_effect=[passed, control]):
            result = api["exercise"](Path("."), subset)
        self.assertEqual(result["observations"][0]["calls"], 1)
        with patch("subprocess.run", side_effect=subprocess.CalledProcessError(101, "cargo")), \
             self.assertRaises(subprocess.CalledProcessError):
            api["exercise"](Path("."), subset)


if __name__ == "__main__":
    unittest.main()
