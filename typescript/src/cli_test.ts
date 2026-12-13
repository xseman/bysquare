import {
	expect,
	test,
} from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const CLI_PATH = join(import.meta.dir, "cli.ts");
const PACKAGE_PATH = join(import.meta.dir, "../package.json");
const PACKAGE_TEXT = readFileSync(PACKAGE_PATH, "utf8");
const PACKAGE_JSON = JSON.parse(PACKAGE_TEXT);
const PKG_VERSION: string = PACKAGE_JSON.version;
const EXAMPLE_JSON = join(import.meta.dir, "../../examples/cli/example.json");
const EXAMPLE_JSONL = join(import.meta.dir, "../../examples/cli/example.jsonl");
const EXAMPLE_INVOICE_JSON = join(import.meta.dir, "../../examples/cli/invoice.json");

// Base32hex alphabet: digits 0-9 and letters A-V
const BASE32HEX_PATTERN = /^[0-9A-V]+$/;

const EXAMPLE_QR = "0804Q000AEM958SPQK31JJFA00H0OBFGMH6PKV0OQSNQPQK5KCH0BB12EJI6C2NFLCHS43I7E8NVVNCAMCF3GSRUMS4EK680FG7L2H6H9UDVLMR955998RVVVBUV000";

async function runCli(args: string[], stdin?: string): Promise<{
	stdout: string;
	stderr: string;
	exitCode: number;
}> {
	const proc = Bun.spawn(["bun", CLI_PATH, ...args], {
		stdin: "pipe",
		stdout: "pipe",
		stderr: "pipe",
	});

	if (stdin && proc.stdin) {
		proc.stdin.write(stdin);
	}
	proc.stdin?.end();

	const [stdout, stderr] = await Promise.all([
		new Response(proc.stdout).text(),
		new Response(proc.stderr).text(),
	]);

	await proc.exited;

	return {
		stdout: stdout.trim(),
		stderr: stderr.trim(),
		exitCode: proc.exitCode ?? 0,
	};
}

test("version command", async () => {
	const result = await runCli(["version"]);

	expect(result.exitCode).toBe(0);
	expect(result.stdout).toBe(`bysquare version ${PKG_VERSION}`);
});

test("help command", async () => {
	const result = await runCli(["help"]);

	expect(result.exitCode).toBe(0);
	expect(result.stdout).toContain("USAGE:");
	expect(result.stdout).toContain("bysquare pay encode");
	expect(result.stdout).toContain("bysquare pay decode");
	expect(result.stdout).toContain("bysquare invoice encode");
	expect(result.stdout).toContain("bysquare decode");
});

test("no arguments shows usage", async () => {
	const result = await runCli([]);

	expect(result.exitCode).toBe(1);
	expect(result.stderr).toContain("USAGE:");
});

test("unknown command shows error", async () => {
	const result = await runCli(["invalid"]);

	expect(result.exitCode).toBe(1);
	expect(result.stderr).toContain("Unknown command: invalid");
});

test("pay encode with JSON file", async () => {
	const result = await runCli(["pay", "encode", EXAMPLE_JSON]);

	expect(result.exitCode).toBe(0);
	expect(result.stdout).toMatch(BASE32HEX_PATTERN);
	expect(result.stdout.length).toBeGreaterThan(50);
});

test("pay encode with JSONL file", async () => {
	const result = await runCli(["pay", "encode", EXAMPLE_JSONL]);

	expect(result.exitCode).toBe(0);
	const lines = result.stdout.split("\n");
	expect(lines.length).toBe(2);
	expect(lines[0]).toMatch(BASE32HEX_PATTERN);
	expect(lines[1]).toMatch(BASE32HEX_PATTERN);
});

test("pay encode from stdin", async () => {
	const input = JSON.stringify({
		invoiceId: "test",
		payments: [{
			type: 1,
			amount: 100,
			bankAccounts: [{ iban: "SK9611000000002918599669" }],
			currencyCode: "EUR",
			beneficiary: { name: "Test" },
		}],
	});

	const result = await runCli(["pay", "encode", "-"], input);

	expect(result.exitCode).toBe(0);
	expect(result.stdout).toMatch(BASE32HEX_PATTERN);
});

for (const flag of ["--no-deburr", "--no-validate"]) {
	test(`pay encode with ${flag} flag`, async () => {
		const result = await runCli(["pay", "encode", flag, EXAMPLE_JSON]);

		expect(result.exitCode).toBe(0);
		expect(result.stdout).toMatch(BASE32HEX_PATTERN);
	});
}

for (
	const { version, prefix } of [
		{ version: "1.0.0", prefix: "00" },
		{ version: "1.1.0", prefix: "04" },
		{ version: "1.2.0", prefix: "08" },
	]
) {
	test(`pay encode with --spec-version ${version}`, async () => {
		const result = await runCli(["pay", "encode", "-s", version, EXAMPLE_JSON]);

		expect(result.exitCode).toBe(0);
		expect(result.stdout).toMatch(new RegExp(`^${prefix}`));
	});
}

test.each([
	"9.9.9",
	"toString",
])("pay encode with invalid spec version %s", async (specVersion) => {
	const result = await runCli(["pay", "encode", "-s", specVersion, EXAMPLE_JSON]);

	expect(result.exitCode).toBe(1);
	expect(result.stderr).toContain("unsupported spec version");
});

test("pay encode with missing file", async () => {
	const result = await runCli(["pay", "encode", "nonexistent.json"]);

	expect(result.exitCode).toBe(1);
	expect(result.stderr).toContain("doesn't exist");
});

test("pay encode with no file argument", async () => {
	const result = await runCli(["pay", "encode"]);

	expect(result.exitCode).toBe(1);
	expect(result.stderr).toContain("missing input file argument");
});

test("pay decode QR string", async () => {
	const result = await runCli(["pay", "decode", EXAMPLE_QR]);

	expect(result.exitCode).toBe(0);

	const parsed = JSON.parse(result.stdout);
	expect(parsed.invoiceId).toBe("random-id");
	expect(parsed.payments).toHaveLength(1);
	expect(parsed.payments[0].amount).toBe(100);
});

test("pay decode from stdin", async () => {
	const result = await runCli(["pay", "decode", "-"], EXAMPLE_QR);

	expect(result.exitCode).toBe(0);

	const parsed = JSON.parse(result.stdout);
	expect(parsed.invoiceId).toBe("random-id");
});

test("pay decode with no argument", async () => {
	const result = await runCli(["pay", "decode"]);

	expect(result.exitCode).toBe(1);
	expect(result.stderr).toContain("missing QR string argument");
});

test("pay encode and decode round trip", async () => {
	const encodeResult = await runCli(["pay", "encode", EXAMPLE_JSON]);
	expect(encodeResult.exitCode).toBe(0);

	const qrString = encodeResult.stdout;
	const decodeResult = await runCli(["pay", "decode", qrString]);
	expect(decodeResult.exitCode).toBe(0);

	const decoded = JSON.parse(decodeResult.stdout);
	expect(decoded.invoiceId).toBe("random-id");
	expect(decoded.payments[0].variableSymbol).toBe("123");
});

test("auto-detect decode pay QR string", async () => {
	const result = await runCli(["decode", EXAMPLE_QR]);

	expect(result.exitCode).toBe(0);

	const parsed = JSON.parse(result.stdout);
	expect(parsed.invoiceId).toBe("random-id");
	expect(parsed.payments).toHaveLength(1);
	expect(parsed.payments[0].amount).toBe(100);
});

test("invoice encode, decode, and auto-detect round trip", async () => {
	const encodeResult = await runCli(["invoice", "encode", EXAMPLE_INVOICE_JSON]);

	expect(encodeResult.exitCode).toBe(0);
	expect(encodeResult.stdout).toMatch(BASE32HEX_PATTERN);

	const decodeResult = await runCli(["invoice", "decode", encodeResult.stdout]);

	expect(decodeResult.exitCode).toBe(0);
	expect(JSON.parse(decodeResult.stdout).invoiceId).toBe("FV2024001");

	const autoResult = await runCli(["decode", encodeResult.stdout]);

	expect(autoResult.exitCode).toBe(0);
	expect(JSON.parse(autoResult.stdout).invoiceId).toBe("FV2024001");
});

test.each([
	{ command: "pay", file: EXAMPLE_JSON },
	{ command: "invoice", file: EXAMPLE_INVOICE_JSON },
])("reports unknown flag cleanly for $command encode", async ({ command, file }) => {
	const result = await runCli([command, "encode", "--unknown-flag", file]);

	expect(result.exitCode).toBe(1);
	expect(result.stderr).toStartWith("Error:");
	expect(result.stderr).not.toContain("Fatal error:");
});
