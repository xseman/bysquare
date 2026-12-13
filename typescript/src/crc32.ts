import { CRC32_TABLE } from "lzma1";

const textEncoder = new TextEncoder();

/**
 * Computes the CRC32 checksum of raw bytes.
 */
export function crc32Bytes(encoded: Uint8Array): number {
	let crc = 0 ^ (-1);

	for (let i = 0; i < encoded.length; i++) {
		crc = (crc >>> 8) ^ CRC32_TABLE[(crc ^ encoded[i]) & 0xFF];
	}

	return (crc ^ (-1)) >>> 0;
}

/**
 * Computes the CRC32 checksum of a given string.
 */
export function crc32(data: string): number {
	return crc32Bytes(textEncoder.encode(data));
}
