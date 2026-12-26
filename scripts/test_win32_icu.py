"""Portable clause checks plus independent differential tests on hosts with ICU."""
import ctypes
import ctypes.util
from itertools import product
import json
from pathlib import Path
import re
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
PARTS = ('primary', 'secondary', 'tertiary')


class IcuClauses(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        apis = json.loads((ROOT / "metadata/contracts.json").read_text())["apis"]
        cls.calls = {a["id"].rsplit("::", 1)[-1]: a for a in apis
                     if a["feature"] == 'proof-win32-icu'}

    def clauses(self, name, kind='ensures'):
        return {''.join(s.split()) for s in self.calls[name][kind]}

    def test_signed_element_extraction(self):
        for part, formula in zip(PARTS, ('((order@+4294967296)/65536)%65536',
                                         '((order@+4294967296)/256)%256',
                                         '(order@+4294967296)%256')):
            name = f'ucol_{part}Order'
            self.assertEqual(self.clauses(name), {'result@==' + formula})
            self.assertFalse(self.clauses(name, 'requires'))

    def test_length_and_search_bounds(self):
        self.assertIn('length@>=0==>result@<=length@&&length@<=2*result@',
                      self.clauses('u_countChar32'))
        self.assertIn('length@>=0&&2*number@<length@==>result@!=0',
                      self.clauses('u_strHasMoreChar32Than'))
        for name in ('u_strFindFirst', 'u_strFindLast'):
            self.assertIn('sublength@==0==>result.addr_logic()==s.addr_logic()',
                          self.clauses(name))
            self.assertIn('length@>=0&&sublength@>length@==>result.is_null_logic()',
                          self.clauses(name))
        for name in ('u_memchr32', 'u_memrchr32'):
            self.assertIn('c@>0xffff&&!result.is_null_logic()==>'
                          'result.addr_logic()@+4<=s.addr_logic()@+2*count@',
                          self.clauses(name))

    def test_conversion_destinations_and_substitutions(self):
        names = {n for n in self.calls if n.startswith(('u_strFrom', 'u_strToUTF32'))}
        self.assertEqual(len(names), 9)
        for name in names:
            self.assertIn('result.is_null_logic()||result==dest', self.clauses(name))
            if name.endswith('WithSub'):
                self.assertIn('subchar@==-1||(0<=subchar@&&subchar@<=0x10ffff'
                              '&&(subchar@<0xd800||subchar@>0xdfff))',
                              self.clauses(name, 'requires'))
        self.assertIn('srclength@>=0==>destcapacity@>=srclength@',
                      self.clauses('u_strFromUTF8Lenient', 'requires'))


def system_library(stem):
    soname = ctypes.util.find_library(stem)
    match = re.fullmatch(r'lib' + stem + r'\.so\.(\d+)', soname or '')
    if not match:
        raise unittest.SkipTest(f'no versioned system {stem} library')
    return ctypes.CDLL(soname), '_' + match[1]


def signed_elements():
    yield from (-(1 << 31), -1, 0, 1, (1 << 31) - 1)
    for shift, sign, delta in product(range(31), (-1, 1), (-1, 0, 1)):
        yield sign * (1 << shift) + delta
    for word in range(65536):
        yield word
        yield ctypes.c_int32((word << 16) + 0xfda5).value
        yield ctypes.c_int32((0xa5a5 << 16) + word).value


@unittest.skipUnless(sys.platform.startswith('linux'), 'uses versioned Linux ICU symbols')
class SystemIcu(unittest.TestCase):
    def test_ascii_closure(self):
        lib, suffix = system_library('icuuc')
        f = getattr(lib, 'u_getFC_NFKC_Closure' + suffix)
        i32 = ctypes.c_int32
        f.argtypes = [i32, ctypes.POINTER(ctypes.c_uint16), i32, ctypes.POINTER(i32)]
        f.restype = i32
        for code in range(128):
            status = i32()
            self.assertEqual(f(code, None, 0, ctypes.byref(status)), 0, code)
            self.assertLessEqual(status.value, 0)

    def test_destination_identity(self):
        lib, suffix = system_library('icuuc')
        word = ctypes.c_uint16
        ptr = ctypes.POINTER(word)
        for name in ('u_strcat', 'u_strncat', 'u_strcpy', 'u_strncpy',
                     'u_memcpy', 'u_memmove', 'u_memset'):
            counted = name not in ('u_strcat', 'u_strcpy')
            f = getattr(lib, name + suffix)
            f.argtypes = [ptr, word if name == 'u_memset' else ptr]
            if counted:
                f.argtypes = [*f.argtypes, ctypes.c_int32]
            f.restype = ctypes.c_void_p
            for count in (0, 1, 3):
                dst = (word * 9)(65, 66, 67, 0)
                src = (word * 4)(68, 69, 0)
                args = [dst, 80 if name == 'u_memset' else src]
                if counted:
                    args.append(count)
                self.assertEqual(f(*args), ctypes.addressof(dst), (name, count))

    def test_collation_orders(self):
        lib, suffix = system_library('icui18n')
        funcs = [getattr(lib, f'ucol_{part}Order{suffix}') for part in PARTS]
        for f in funcs:
            f.argtypes = [ctypes.c_int32]
            f.restype = ctypes.c_int32
        for signed in signed_elements():
            n = signed + (1 << 32)
            expected = (n // 65536 % 65536, n // 256 % 256, n % 256)
            self.assertEqual(tuple(f(signed) for f in funcs), expected, signed)

    def test_embedded_nul_and_unpaired_surrogates(self):
        lib, suffix = system_library('icuuc')
        count = getattr(lib, 'u_countChar32' + suffix)
        more = getattr(lib, 'u_strHasMoreChar32Than' + suffix)
        count.argtypes = [ctypes.POINTER(ctypes.c_uint16), ctypes.c_int32]
        count.restype = ctypes.c_int32
        more.argtypes = [*count.argtypes, ctypes.c_int32]
        more.restype = ctypes.c_int8
        for n in range(6):
            for units in product((0, 0x41, 0xd801, 0xdc11), repeat=n):
                buffer = (ctypes.c_uint16 * (n + 1))(*units)
                for length in (-1, n):
                    end = units.index(0) if length < 0 and 0 in units else n
                    pairs = sum(a == 0xd801 and b == 0xdc11
                                for a, b in zip(units[:end], units[1:end]))
                    expected = end - pairs
                    self.assertEqual(count(buffer, length), expected, (units, length))
                    for threshold in range(-1, n + 1):
                        self.assertEqual(bool(more(buffer, length, threshold)),
                                         expected > threshold, (units, length, threshold))


if __name__ == '__main__':
    unittest.main()
