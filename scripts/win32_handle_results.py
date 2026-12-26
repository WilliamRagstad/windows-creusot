#!/usr/bin/env python3
"""Check every sentinel-filtered Win32 free function against its concrete result type."""

import json
from pathlib import Path
import re
import runpy
import unittest

ROOT = Path(__file__).resolve().parents[1]
FUNCTION = re.compile(r'^pub (?:unsafe )?fn (\w+)([\s\S]*?)\n\}', re.M)
GUARD = '(!result__.is_invalid()).then_some(result__).ok_or_else(windows_core::Error::from_thread)'
SENTINEL_BINDINGS = {
    'windows::Win32::Networking::WinSock::SOCKET':
        ('s.0!=INVALID_SOCKET.0', 'pub const INVALID_SOCKET: SOCKET = SOCKET(-1i32 as usize);'),
    'windows::Win32::Networking::WinSock::WSAEVENT':
        ('s.0!=WSA_INVALID_EVENT.0', 'pub const WSA_INVALID_EVENT: WSAEVENT = WSAEVENT(0);'),
}


def filtered(module, source):
    """Recognize the pinned projection's guard, failing closed on a changed implementation."""
    seen = 0
    for match in FUNCTION.finditer(source):
        name, body = match.groups()
        if '.is_invalid()' not in body:
            continue
        api = '::'.join(('windows', *module, name))
        result = re.search(r'-> windows_core::Result<([\w:]+)>', body.split('{', 1)[0])
        if not result or not body.rstrip().endswith(GUARD) or body.count('.is_invalid()') != 1:
            raise ValueError(f'{api}: changed projection guard')
        path = list(module)
        for part in result[1].split('::'):
            if part == 'super':
                path.pop()
            else:
                path.append(part)
        seen += 1
        yield api, '::'.join(('windows', *path))
    if seen != source.count(GUARD):
        raise ValueError(f'{"::".join(module)}: unparsed projection guard')


def check_clause(clauses, handle, invalid):
    """Compare the whole Ok predicate with the reviewed sentinel or its De Morgan form."""
    negated = '!(' + re.sub(r'\s+', '', invalid.replace('self.', 's.')) + ')'
    allowed = {negated}
    if invalid == 'self.0.is_null_logic() || self.0.addr_logic() == usize::MAX':
        allowed.add('!s.0.is_null_logic()&&s.0.addr_logic()!=usize::MAX')
    if invalid == 'self.0.is_null_logic()':
        allowed.add('!s.0.is_null_logic()')
    if handle in SENTINEL_BINDINGS:
        allowed.add(SENTINEL_BINDINGS[handle][0])
    for clause in clauses:
        arm = re.fullmatch(r'matchresult\{Ok\((\w+)\)=>(.+),Err\(_\)=>true,?\}',
                           re.sub(r'\s+', '', clause))
        if arm and re.sub(r'\b' + arm[1] + r'\.', 's.', arm[2]) in allowed:
            return True
    return False


def audit():
    package, _ = runpy.run_path(str(ROOT / 'scripts/check-bindings.py'))['packages']()
    windows = Path(package['manifest_path']).parent / 'src/Windows'
    types = runpy.run_path(str(ROOT / 'scripts/check-handles.py'))['inventory']()['types']
    invalid = {t['path']: t['ensures'] for t in types}
    winsock = (windows / 'Win32/Networking/WinSock/mod.rs').read_text(encoding='utf-8')
    for handle, (_, declaration) in SENTINEL_BINDINGS.items():
        if declaration not in winsock.splitlines():
            raise ValueError(f'{handle}: sentinel constant changed')
    catalog = json.loads((ROOT / 'metadata/contracts.json').read_text(encoding='utf-8'))['apis']
    by_id = {a['id']: a for a in catalog}
    found = {}
    for path in sorted((windows / 'Win32').rglob('mod.rs')):
        source = path.read_text(encoding='utf-8')
        if '.is_invalid()' not in source:
            continue
        module = path.parent.relative_to(windows).parts
        for api, handle in filtered(module, source):
            if api not in by_id or api in found:
                raise ValueError(f'{api}: missing contract or duplicate projection')
            if not check_clause(by_id[api]['ensures'], handle, invalid[handle]):
                raise ValueError(f'{api}: missing exact sentinel exclusion for {handle}')
            found[api] = handle
    dedicated = {a['id'] for a in catalog if a['contract'].endswith('/handle_results.rs')}
    if not found or not dedicated or dedicated - found.keys():
        raise ValueError(f'unmatched handle projections: {sorted(dedicated - found.keys())}')
    return found


class SentinelMutationTests(unittest.TestCase):
    def test_strict_success_branch(self):
        invalid = 'self.0.is_null_logic() || self.0.addr_logic() == usize::MAX'
        clause = 'match result { Ok(h) => !(h.0.is_null_logic() || h.0.addr_logic() == usize::MAX), Err(_) => true }'
        self.assertTrue(check_clause([clause], 'HANDLE', invalid))
        for mutation in [clause.replace('||', '&&'), clause.replace('!(', '('),
                         clause.replace('usize::MAX', '0'), clause.replace('Ok(h)', 'Err(h)'),
                         clause.replace(' || h.0.addr_logic() == usize::MAX', ''), 'true']:
            with self.subTest(mutation=mutation):
                self.assertFalse(check_clause([mutation], 'HANDLE', invalid))

    def test_non_interchangeable_handles(self):
        clause = 'match result { Ok(h) => !h.0.is_null_logic(), Err(_) => true }'
        self.assertTrue(check_clause([clause], 'HWND', 'self.0.is_null_logic()'))
        self.assertFalse(check_clause([clause], 'SOCKET', 'self.0 == usize::MAX'))
        self.assertFalse(check_clause([clause], 'EVT_HANDLE', 'self.0@ == 0'))

    def test_guard_drift(self):
        fn = 'pub unsafe fn Open() -> windows_core::Result<super::Foundation::HANDLE> {\n' + GUARD + '\n}'
        module = ('Win32', 'Example')
        self.assertEqual(list(filtered(module, fn)),
                         [('windows::Win32::Example::Open', 'windows::Win32::Foundation::HANDLE')])
        with self.assertRaisesRegex(ValueError, 'changed projection guard'):
            list(filtered(module, fn.replace('(!result__', '(result__')))
        with self.assertRaisesRegex(ValueError, 'unparsed projection guard'):
            list(filtered(module, fn.replace('pub unsafe fn', 'pub unsafe extern "system" fn')))


if __name__ == '__main__':
    entries = audit()
    print(f'Matched {len(entries)} filtered Win32 free functions across '
          f'{len({s.rsplit("::", 1)[0] for s in entries})} namespaces '
          f'and {len(set(entries.values()))} distinct handle types')
    unittest.main()
