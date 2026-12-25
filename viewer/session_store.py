"""EasyLive sessions in the current user's macOS login Keychain."""

from __future__ import annotations

import ctypes as ct
from dataclasses import asdict
import json

from easylive import CloudAccount, Country, load_countries


def encode_session(account: CloudAccount) -> bytes:
    # Explicit allowlist. Refresh devices from the server on every restore.
    return json.dumps({
        'account': account.account,
        'country': asdict(account.country),
        'login_id': account.login_id,
        'user_id': account.user_id,
        'token': account.token,
        'api_domain': account.api_domain,
        'relay_web': account.relay_web,
        'mqtt_web': account.mqtt_web,
        'client_uuid': account.client_uuid,
    }).encode('utf-8')


def decode_session(data: bytes) -> CloudAccount:
    fields = json.loads(data)
    if not isinstance(fields, dict) or not isinstance(fields.get('country'), dict):
        raise ValueError('Invalid saved session')
    country = Country(**fields.pop('country'))
    if not all(isinstance(value, str) for value in fields.values()):
        raise ValueError('Invalid session fields')
    account = CloudAccount(country=country, **fields)
    if not account.authenticated or not account.client_uuid or account.api_domain != country.api_domain:
        raise ValueError('Incomplete saved session')
    return account


class SessionStore:
    """One generic password per random handle, with no secrets in process arguments."""

    service = b'Channel One - EasyLive'
    _not_found = -25300

    def __init__(self):
        sec = ct.CDLL('/System/Library/Frameworks/Security.framework/Security')
        core = ct.CDLL('/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation')
        ptr, size, string = ct.c_void_p, ct.c_uint32, ct.c_char_p
        key = [ptr, size, string, size, string]
        self._add = sec.SecKeychainAddGenericPassword
        self._add.argtypes = key + [size, string, ct.POINTER(ptr)]
        self._find = sec.SecKeychainFindGenericPassword
        self._find.argtypes = key + [ct.POINTER(size), ct.POINTER(ptr), ct.POINTER(ptr)]
        self._free = sec.SecKeychainItemFreeContent
        self._free.argtypes = [ptr, ptr]
        self._delete = sec.SecKeychainItemDelete
        self._delete.argtypes = [ptr]
        self._release = core.CFRelease
        self._release.argtypes = [ptr]
        self._release.restype = None

    @staticmethod
    def _check(status: int):
        if status:
            raise OSError(status, 'Keychain operation failed')

    def _key(self, handle: str):
        name = handle.encode('ascii')
        return None, len(self.service), self.service, len(name), name

    def save(self, handle: str, account: CloudAccount):
        self._put(handle, encode_session(account))

    def save_a(self, handle, username, password, country):
        # AEx accepts a password at startup, unlike the resumable V3 API.
        # Keep it in a separate Keychain item, never on CloudAccount.
        data = json.dumps([username, password, country.abbr]).encode('utf-8')
        self._put('p2pa-' + handle, data)

    def load_a(self, handle):
        data = self._get('p2pa-' + handle)
        if data is None:
            return None
        values = json.loads(data)
        if not isinstance(values, list) or len(values) != 3 or not all(
                isinstance(value, str) and value for value in values):
            raise ValueError('Invalid saved P2P(A) sign-in')
        username, password, region = values
        country = next((c for c in load_countries() if c.abbr == region), None)
        if country is None:
            raise ValueError('Unknown P2P(A) region')
        return username, password, country

    def delete_a(self, handle):
        self.delete('p2pa-' + handle)

    def _put(self, handle, data):
        self._check(self._add(*self._key(handle), len(data), data, None))

    def load(self, handle: str) -> CloudAccount | None:
        data = self._get(handle)
        return decode_session(data) if data is not None else None

    def _get(self, handle):
        length, data = ct.c_uint32(), ct.c_void_p()
        status = self._find(*self._key(handle), ct.byref(length), ct.byref(data), None)
        if status == self._not_found:
            return None
        self._check(status)
        try:
            return ct.string_at(data, length.value)
        finally:
            self._free(None, data)

    def delete(self, handle: str):
        item = ct.c_void_p()
        status = self._find(*self._key(handle), None, None, ct.byref(item))
        if status == self._not_found:
            return
        self._check(status)
        try:
            self._check(self._delete(item))
        finally:
            self._release(item)
