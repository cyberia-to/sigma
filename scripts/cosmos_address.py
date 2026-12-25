#!/usr/bin/env python3
"""The same Cosmos account under another chain's prefix.

    python3 scripts/cosmos_address.py <address> <prefix> [prefix ...]

Chains of coin type 118 (Cosmos Hub, Celestia, Akash, Osmosis, …) give one key
one 20-byte account, written with each chain's own prefix: Keplr shows them as
different addresses, and one is computed from another without the key. A chain
of another coin type (Ethermint's 60, Terra's 330) holds another account — this
script cannot know it.
"""
import sys

ALPHABET = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"


def polymod(values):
    gen = [0x3B6A57B2, 0x26508E6D, 0x1EA119FA, 0x3D4233DD, 0x2A1462B3]
    chk = 1
    for v in values:
        top = chk >> 25
        chk = (chk & 0x1FFFFFF) << 5 ^ v
        for i in range(5):
            chk ^= gen[i] if (top >> i) & 1 else 0
    return chk


def expand(prefix):
    return [ord(c) >> 5 for c in prefix] + [0] + [ord(c) & 31 for c in prefix]


def decode(address):
    prefix, _, rest = address.rpartition("1")
    data = [ALPHABET.index(c) for c in rest]
    if not prefix or polymod(expand(prefix) + data) != 1:
        sys.exit(f"{address}: not a bech32 address (bad checksum)")
    return prefix, data[:-6]


def encode(prefix, data):
    mod = polymod(expand(prefix) + data + [0] * 6) ^ 1
    checksum = [(mod >> 5 * (5 - i)) & 31 for i in range(6)]
    return prefix + "1" + "".join(ALPHABET[d] for d in data + checksum)


if len(sys.argv) < 3:
    sys.exit(__doc__)
_, account = decode(sys.argv[1].strip().lower())
for prefix in sys.argv[2:]:
    print(encode(prefix, account))
