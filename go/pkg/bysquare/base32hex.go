package bysquare

import (
	"encoding/base32"
	"strings"
)

// EncodeBase32Hex encodes bytes to Base32Hex string using RFC 4648 extended hex alphabet.
//
// Uses the standard library encoding/base32.HexEncoding which implements the same
// base32hex alphabet: "0123456789ABCDEFGHIJKLMNOPQRSTUV".
func EncodeBase32Hex(input []byte, addPadding bool) string {
	enc := base32.HexEncoding
	if !addPadding {
		enc = enc.WithPadding(base32.NoPadding)
	}

	return enc.EncodeToString(input)
}

func toUpperASCII(s string) string {
	return strings.Map(func(r rune) rune {
		if 'a' <= r && r <= 'z' {
			return r - 'a' + 'A'
		}

		return r
	}, s)
}

// DecodeBase32Hex decodes Base32Hex string to bytes using RFC 4648 extended hex alphabet.
//
// Uses the standard library encoding/base32.HexEncoding with preprocessing for loose mode.
// Loose mode handles lowercase input and missing padding for QR code compatibility.
func DecodeBase32Hex(input string, loose bool) ([]byte, error) {
	if input == "" {
		return []byte{}, nil
	}

	if strings.ContainsAny(input, "\r\n") {
		return nil, ErrInvalidBase32Hex
	}

	// Loose mode: normalize ASCII letters to uppercase and strip trailing
	// padding so unpadded or partially padded strings decode cleanly.
	if loose {
		input = strings.TrimRight(toUpperASCII(input), "=")
		if input == "" {
			return nil, ErrInvalidBase32Hex
		}
	}

	// No group of 5 bytes ends after 1, 3 or 6 characters. The unpadded
	// decoder drops such a tail instead of rejecting it.
	switch len(strings.TrimRight(input, "=")) % 8 {
	case 1, 3, 6:
		return nil, ErrInvalidBase32Hex
	}

	// Padded input comes in whole blocks of 8. The padded decoder accepts
	// extra "=" after the padding a block needs.
	if !loose && strings.Contains(input, "=") && len(input)%8 != 0 {
		return nil, ErrInvalidBase32Hex
	}

	// Determine encoder based on padding presence. Loose input has no trailing
	// padding left, so any "=" in it is misplaced and the unpadded encoder
	// rejects it.
	enc := base32.HexEncoding
	if loose || !strings.Contains(input, "=") {
		enc = enc.WithPadding(base32.NoPadding)
	}

	result, err := enc.DecodeString(input)
	if err != nil {
		return nil, ErrInvalidBase32Hex
	}

	return result, nil
}
