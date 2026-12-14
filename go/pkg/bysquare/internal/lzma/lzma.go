// Package lzma is the LZMA1 framing the specification uses: lc=3, lp=0,
// pb=2, a 2^17 dictionary, and a stream whose 13-byte header the QR payload
// omits and Decompress puts back.
package lzma

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"io"
	"slices"

	"github.com/ulikunitz/xz/lzma"
)

// headerSize is the LZMA stream header the QR leaves out: Compress strips
// it, Decompress rebuilds it from the fixed properties and the payload
// length.
//
//	+---------------+---------------------------+-------------------+
//	|      1B       |           4B              |         8B        |
//	+---------------+---------------------------+-------------------+
//	| Properties    | Dictionary Size           | Uncompressed Size |
//	| 0x5D          | 0x00020000 (2^17)         | (little-endian)   |
//	+---------------+---------------------------+-------------------+
//
// Properties byte: (pb * 5 + lp) * 9 + lc = (2 * 5 + 0) * 9 + 3 = 0x5D
const (
	headerSize          = 13
	maxDictCap          = 131_072 // 2^17
	maxDecompressedSize = 65_535  // 2^16 - 1
)

// Compress packs data as an LZMA1 stream (lc=3, lp=0, pb=2, 128 KiB
// dictionary) and returns the body without the stream header.
//
// @see 3.11.
func Compress(data []byte) ([]byte, error) {
	var buf bytes.Buffer

	// Create LZMA writer with custom properties
	// Dictionary size: 2^17 = 131072
	config := lzma.WriterConfig{
		Properties: &lzma.Properties{
			LC: 3, // Literal context bits
			LP: 0, // Literal position bits
			PB: 2, // Position bits
		},
		DictCap: 131_072, // 2^17
		Size:    int64(len(data)),
	}

	writer, err := config.NewWriter(&buf)
	if err != nil {
		return nil, fmt.Errorf("failed to create LZMA writer: %w", err)
	}

	if _, err := writer.Write(data); err != nil {
		return nil, fmt.Errorf("failed to write data: %w", err)
	}

	if err := writer.Close(); err != nil {
		return nil, fmt.Errorf("failed to close writer: %w", err)
	}

	return buf.Bytes()[headerSize:], nil
}

// Decompress unpacks a headerless LZMA1 body of the given uncompressed
// size: the decompressor needs the stream header to read the body, and
// bysquare stores only the body, so the header is rebuilt first.
//
// @see 3.11.
func Decompress(compressed []byte, uncompressedSize int) ([]byte, error) {
	if uncompressedSize < 0 || uncompressedSize > maxDecompressedSize {
		return nil, fmt.Errorf("invalid uncompressed size: %d", uncompressedSize)
	}

	// Matches cannot reach further back than the decompressed output, and
	// passing DictCap explicitly stops lzma.NewReader from allocating its
	// 8 MiB default dictionary on every decode.
	dictCap := min(max(uncompressedSize, lzma.MinDictCap), maxDictCap)

	header := make([]byte, headerSize)
	header[0] = 0x5D // lc=3, lp=0, pb=2
	binary.LittleEndian.PutUint32(header[1:], uint32(dictCap))
	binary.LittleEndian.PutUint64(header[5:], uint64(uncompressedSize))

	fullData := slices.Concat(header, compressed)

	reader, err := (lzma.ReaderConfig{DictCap: dictCap}).NewReader(bytes.NewReader(fullData))
	if err != nil {
		return nil, fmt.Errorf("failed to create LZMA reader: %w", err)
	}

	var buf bytes.Buffer
	if _, err := io.Copy(&buf, io.LimitReader(reader, int64(uncompressedSize)+1)); err != nil {
		return nil, fmt.Errorf("failed to decompress: %w", err)
	}

	if buf.Len() > uncompressedSize {
		return nil, fmt.Errorf("decompressed size %d exceeds declared length %d", buf.Len(), uncompressedSize)
	}

	return buf.Bytes(), nil
}
