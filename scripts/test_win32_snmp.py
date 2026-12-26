"""Regression cases for WinSNMP's overloaded SNMPAPI_STATUS and packed ABI."""
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
FAMILY = 'windows::Win32::NetworkManagement::Snmp::Snmp'


class WinSnmp(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        apis = json.loads((ROOT / "metadata/contracts.json").read_text())["apis"]
        cls.calls = {
            entry["id"].removeprefix(FAMILY): entry
            for entry in apis if entry["feature"] == 'proof-win32-snmp'
        }

    def clauses(self, name, kind='ensures'):
        return {''.join(s.split()) for s in self.calls[name][kind]}

    def test_status_is_distinct_from_counts_and_handles(self):
        # The header uses SNMPAPI_STATUS even for byte counts and positions.
        counts = set('CountVbl DecodeMsg EncodeMsg EntityToStr OidCopy OidToStr SetVb StrToOid'.split())
        handles = set(('CreatePdu CreateSession CreateVbl DuplicatePdu DuplicateVbl '
                       'Open StrToContext StrToEntity').split())
        comparisons = {'Util' + t + mode for t in ('Oid', 'Octets') for mode in ('Cmp', 'NCmp')}
        status = {name for name in self.calls if 'result@==0||result@==1' in self.clauses(name)}
        self.assertEqual(len(status), 31)
        self.assertEqual(set(self.calls) - status, counts | handles | comparisons)

    def test_one_based_reads_and_updates(self):
        for name in ('GetVb', 'DeleteVb'):
            self.assertIn('index@==0==>result@==0', self.clauses(name))
        update = self.clauses('SetVb')
        self.assertIn('index@!=0==>result@==0||result==index', update)
        self.assertNotIn('index@==0==>result@==0', update)
        self.assertIn('name.is_null_logic()==>index@>0&&!value.is_null_logic()',
                      self.clauses('SetVb', 'requires'))

    def test_returned_length_includes_terminator(self):
        for name in ('EntityToStr', 'OidToStr'):
            post = self.clauses(name)
            self.assertIn('result@<=(^string)@.len()', post)
            self.assertIn('result@>0==>(^string)@[result@-1]@==0', post)
            self.assertIn('0<(*string)@.len()&&(*string)@.len()<=u32::MAX@',
                          self.clauses(name, 'requires'))
        self.assertIn('result@<=1408', self.clauses('OidToStr'))
        for name in ('OidCopy', 'StrToOid'):
            self.assertIn('result@<=128', self.clauses(name))

    def test_packed_descriptors_and_reflexivity(self):
        for ty, field, fixed in [('Oid', 'poid', 4), ('Octets', 'poctets', 8)]:
            for op in ('Cmp', 'NCmp'):
                name = 'Util' + ty + op
                self.assertIn(f'{field}1=={field}2==>result@==0', self.clauses(name))
                pre = self.clauses(name, 'requires')
                for i in (1, 2):
                    self.assertIn(
                        f'!{field}{i}.is_null_logic()&&{field}{i}.addr_logic()@%4==0'
                        f'&&{field}{i}.addr_logic()@+{fixed}+(usize::BITS@/8)<=usize::MAX@+1',
                        pre)


if __name__ == '__main__':
    unittest.main()
