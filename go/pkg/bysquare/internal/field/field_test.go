package field

import (
	"encoding/json"
	"math"
	"os"
	"testing"
)

func TestFormatFloatRequired(t *testing.T) {
	tests := []struct {
		name  string
		input float64
		want  string
	}{
		{"zero", 0, "0"},
		{"whole number", 100, "100"},
		{"two decimals", 100.5, "100.5"},
		{"large amount", 999999.99, "999999.99"},
		{"float artifact rounds away", 0.1 + 0.2, "0.3"},
		{"nine decimals round to eight", 1.123456789, "1.12345679"},
		{"below eight decimals is zero", 0.000000001, "0"},
		{"negative", -12.34, "-12.34"},
		{"twelve digits with decimals", 123456789012.34, "123456789012.34"},
		{"small value without an exponent", 0.0000001, "0.0000001"},
		{"negative value that rounds to zero", -0.000000001, "0"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := FormatFloatRequired(tt.input); got != tt.want {
				t.Errorf("FormatFloatRequired(%v) = %q, want %q", tt.input, got, tt.want)
			}
		})
	}
}

func TestFormatAccountCode(t *testing.T) {
	tests := []struct {
		name  string
		input string
		want  string
	}{
		{"IBAN with spaces", "SK96 1100 0000 0029 1859 9669", "SK9611000000002918599669"},
		{"IBAN with hyphens", "SK96-1100-0000-0029-1859-9669", "SK9611000000002918599669"},
		{"IBAN lowercase", "sk9611000000002918599669", "SK9611000000002918599669"},
		{"BIC lowercase", "tatrskbx", "TATRSKBX"},
		{"IBAN with a tab", "SK96\t1100 0000 0029 1859 9669", "SK9611000000002918599669"},
		{"IBAN with no-break spaces", "SK96\u00a01100\u00a00000\u00a00029\u00a01859\u00a09669", "SK9611000000002918599669"},
		{"IBAN after a byte order mark", "\ufeffSK9611000000002918599669", "SK9611000000002918599669"},
		{"letter outside a to z", "straße", "STRAßE"},
		{"empty", "", ""},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := FormatAccountCode(tt.input); got != tt.want {
				t.Errorf("FormatAccountCode(%q) = %q, want %q", tt.input, got, tt.want)
			}
		})
	}
}

// TestSharedValidations runs the cases both implementations must agree on.
// The TypeScript side reads the same file in src/field_test.ts.
func TestSharedValidations(t *testing.T) {
	type testCase struct {
		Name  string `json:"name"`
		Value string `json:"value"`
		Valid bool   `json:"valid"`
	}

	checks := map[string]func(string) bool{
		"iban":         IsValidIBAN,
		"bic":          IsValidBIC,
		"currencyCode": IsValidCurrencyCode,
		"date":         IsValidDate,
	}

	content, err := os.ReadFile("testdata/validations.json")
	if err != nil {
		t.Fatal(err)
	}

	var groups map[string][]testCase
	if err := json.Unmarshal(content, &groups); err != nil {
		t.Fatal(err)
	}

	if len(groups) != len(checks) {
		t.Fatalf("got %d groups, want %d", len(groups), len(checks))
	}

	for group, testCases := range groups {
		for _, tc := range testCases {
			t.Run(group+"/"+tc.Name, func(t *testing.T) {
				got := checks[group](tc.Value)

				if got != tc.Valid {
					t.Errorf("%s(%q) = %v, want %v", group, tc.Value, got, tc.Valid)
				}
			})
		}
	}
}

func TestIsValidAmount(t *testing.T) {
	tests := []struct {
		name  string
		input float64
		want  bool
	}{
		{"zero", 0, true},
		{"two decimals", 123.45, true},
		{"fifteen digits", 999_999_999_999_999, true},
		{"fifteen characters with decimals", 123456.12345678, true},
		{"fifteen characters above 1e8", 123456789012.34, true},
		{"negative", -0.01, false},
		{"NaN", math.NaN(), false},
		{"positive infinity", math.Inf(1), false},
		{"negative infinity", math.Inf(-1), false},
		{"sixteen digits", 9_999_999_999_999_999, false},
		{"sixteen characters with decimals", 1234567.12345678, false},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			if got := IsValidAmount(tt.input); got != tt.want {
				t.Errorf("IsValidAmount(%v) = %v, want %v", tt.input, got, tt.want)
			}
		})
	}
}
