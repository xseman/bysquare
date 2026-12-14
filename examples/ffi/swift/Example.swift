import Foundation

#if os(Linux)
let libName = "libbysquare.so"
#elseif os(macOS)
let libName = "libbysquare.dylib"
#else
#error("Unsupported platform: dlopen is only available on Linux and macOS")
#endif

guard let lib = dlopen(libName, RTLD_NOW) else {
    let message = dlerror().map { String(cString: $0) } ?? "unknown error"
    fatalError("Failed to load library: \(message)")
}

// Config bitflags
let BYSQUARE_DEBURR: Int32 = 0b00000001  // Bit 0: Enable diacritics removal

// Version values (in high byte, bits 24-31)
let BYSQUARE_VERSION_110: Int32 = 1 << 24  // v1.1.0

// Special config value for default
// PAY defaults:     v1.2.0 + deburr + validate
// Invoice defaults: v1.0.0 + validate (no deburr)
let BYSQUARE_CONFIG_DEFAULT: Int32 = -1

typealias EncodeFunc = @convention(c) (UnsafePointer<CChar>?, Int32) -> UnsafePointer<CChar>?
typealias DecodeFunc = @convention(c) (UnsafePointer<CChar>?) -> UnsafePointer<CChar>?
typealias DetectTypeFunc = @convention(c) (UnsafePointer<CChar>?) -> Int32
typealias FreeFunc = @convention(c) (UnsafeMutablePointer<CChar>?) -> Void

func loadSymbol<T>(_ name: String, as type: T.Type) -> T {
    guard let symbol = dlsym(lib, name) else {
        fatalError("Failed to resolve symbol \(name)")
    }
    return unsafeBitCast(symbol, to: type)
}

let encode = loadSymbol("bysquare_pay_encode", as: EncodeFunc.self)
let decode = loadSymbol("bysquare_pay_decode", as: DecodeFunc.self)
let encodeInvoice = loadSymbol("bysquare_invoice_encode", as: EncodeFunc.self)
let decodeInvoice = loadSymbol("bysquare_invoice_decode", as: DecodeFunc.self)
let detectType = loadSymbol("bysquare_detect_type", as: DetectTypeFunc.self)
let bysquareFree = loadSymbol("bysquare_free", as: FreeFunc.self)

defer {
    dlclose(lib)
}

let paymentJson = """
{
	"payments": [
		{
			"type": 1,
			"amount": 123.45,
			"currencyCode": "EUR",
			"variableSymbol": "987654",
			"beneficiary": {
				"name": "John Doe"
			},
			"bankAccounts": [
				{
					"iban": "SK9611000000002918599669"
				}
			]
		}
	]
}
"""

let invoiceJson = """
{
	"documentType": 0,
	"invoiceId": "FV2024001",
	"issueDate": "20240115",
	"localCurrencyCode": "EUR",
	"supplierParty": {
		"partyName": "Supplier s.r.o.",
		"postalAddress": {
			"streetName": "Hlavna 1",
			"cityName": "Bratislava",
			"postalZone": "81101",
			"country": "SVK"
		}
	},
	"customerParty": {
		"partyName": "Customer a.s."
	},
	"numberOfInvoiceLines": 1,
	"taxCategorySummaries": [
		{
			"classifiedTaxCategory": 0.2,
			"taxExclusiveAmount": 100,
			"taxAmount": 20
		}
	],
	"monetarySummary": {}
}
"""

func readAndFree(_ result: UnsafePointer<CChar>?) -> String {
    guard let result = result else {
        fatalError("Library returned NULL")
    }
    defer { bysquareFree(UnsafeMutablePointer(mutating: result)) }
    return String(cString: result)
}

// Helper function for PAY encode + error handling
func encodeQR(_ json: String, _ config: Int32) -> String {
    let qr = readAndFree(encode(json, config))
    if qr.hasPrefix("ERROR:") {
        fatalError("Encoding error: \(String(qr.dropFirst(6)))")
    }
    return qr
}

// Helper function for invoice encode + error handling
func encodeInvoiceQR(_ json: String, _ config: Int32) -> String {
    let qr = readAndFree(encodeInvoice(json, config))
    if qr.hasPrefix("ERROR:") {
        fatalError("Invoice encoding error: \(String(qr.dropFirst(6)))")
    }
    return qr
}

// PAY: Default config (v1.2.0 + deburr + validate)
let qrDefault = encodeQR(paymentJson, BYSQUARE_CONFIG_DEFAULT)
print("PAY default config: \(qrDefault)")

// PAY: Custom config - version 1.1.0 with deburr only
let qrCustom = encodeQR(paymentJson, BYSQUARE_DEBURR | BYSQUARE_VERSION_110)
print("PAY custom config:  \(qrCustom)")

// PAY: Decode
let decodedJson = readAndFree(decode(qrDefault))
if decodedJson.hasPrefix("ERROR:") {
    fatalError("Decoding error: \(String(decodedJson.dropFirst(6)))")
}
print("PAY decoded: \(decodedJson)")

// Invoice: Encode with defaults (v1.0.0 + validate)
let qrInvoice = encodeInvoiceQR(invoiceJson, BYSQUARE_CONFIG_DEFAULT)
print("Invoice: \(qrInvoice)")

// Invoice: Decode
let decodedInvoice = readAndFree(decodeInvoice(qrInvoice))
if decodedInvoice.hasPrefix("ERROR:") {
    fatalError("Invoice decoding error: \(String(decodedInvoice.dropFirst(6)))")
}
print("Invoice decoded: \(decodedInvoice)")

// Detect type (0=PAY, 1=Invoice, -1=error)
let payType = detectType(qrDefault)
let invoiceType = detectType(qrInvoice)
print("QR type (PAY): \(payType)")
print("QR type (Invoice): \(invoiceType)")

