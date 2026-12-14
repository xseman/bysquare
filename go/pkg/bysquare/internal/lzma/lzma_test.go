package lzma

import (
	"bytes"
	"testing"
)

func TestRoundTrip(t *testing.T) {
	for _, payload := range [][]byte{[]byte(""), []byte("a"), []byte("random-id\t1\t1\t100\tEUR"), bytes.Repeat([]byte("x"), 5000)} {
		compressed, err := Compress(payload)
		if err != nil {
			t.Fatalf("Compress(%d bytes): %v", len(payload), err)
		}

		decompressed, err := Decompress(compressed, len(payload))
		if err != nil {
			t.Fatalf("Decompress(%d bytes): %v", len(payload), err)
		}

		if !bytes.Equal(decompressed, payload) {
			t.Errorf("round trip changed %d-byte payload", len(payload))
		}
	}
}

func TestDecompressGarbage(t *testing.T) {
	if _, err := Decompress([]byte{0xFF, 0xFF, 0xFF, 0xFF}, 10); err == nil {
		t.Error("expected an error for garbage input")
	}
}

func TestDecompressInvalidUncompressedSize(t *testing.T) {
	for _, size := range []int{-1, maxDecompressedSize + 1} {
		if _, err := Decompress([]byte{}, size); err == nil {
			t.Errorf("Decompress(..., %d) succeeded, want error", size)
		}
	}
}

func TestDecompressSmallDictAllocation(t *testing.T) {
	payload := []byte("random-id\t1\t1\t100\tEUR")

	compressed, err := Compress(payload)
	if err != nil {
		t.Fatalf("Compress(): %v", err)
	}

	result := testing.Benchmark(func(b *testing.B) {
		b.Helper()

		for b.Loop() {
			if _, err := Decompress(compressed, len(payload)); err != nil {
				b.Fatal(err)
			}
		}
	})

	// Previously allocated the 8 MiB default dictionary on every decode.
	if result.AllocedBytesPerOp() > 256*1024 {
		t.Errorf("Decompress allocated %d B/op, want <= 256 KiB", result.AllocedBytesPerOp())
	}
}
