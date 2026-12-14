import {
	describe,
	expect,
	test,
} from "bun:test";

import { ValidationError } from "../errors.js";
import { buildInvoiceDataModel } from "./testdata/invoices.js";
import type { DataModel } from "./types.js";
import { InvoiceDocumentType } from "./types.js";
import { validateDataModel } from "./validations.js";

describe("validateDataModel", () => {
	test("valid basic invoice passes validation", () => {
		const model = buildInvoiceDataModel();
		expect(() => validateDataModel(model)).not.toThrow();
	});

	test("valid invoice with all fields passes validation", () => {
		const model = buildInvoiceDataModel({
			taxPointDate: "20240115",
			foreignCurrencyCode: "USD",
			currRate: 1.08,
			referenceCurrRate: 1,
			numberOfInvoiceLines: undefined,
			singleInvoiceLine: {
				itemName: "Test item",
				invoicedQuantity: 5,
			},
		});
		expect(() => validateDataModel(model)).not.toThrow();
	});

	describe("required fields", () => {
		test("rejects empty invoiceId", () => {
			const model = buildInvoiceDataModel({ invoiceId: "" });
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects empty issueDate", () => {
			const model = buildInvoiceDataModel({ issueDate: "" });
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects empty localCurrencyCode", () => {
			const model = buildInvoiceDataModel({ localCurrencyCode: "" });
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects empty supplierParty.partyName", () => {
			const model = buildInvoiceDataModel({
				supplierParty: {
					partyName: "",
					postalAddress: {
						streetName: "Test",
						cityName: "City",
						postalZone: "12345",
						country: "SVK",
					},
				},
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects missing supplierParty", () => {
			const model = { ...buildInvoiceDataModel(), supplierParty: undefined } as unknown as DataModel;
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects missing supplierParty.postalAddress", () => {
			const model = {
				...buildInvoiceDataModel(),
				supplierParty: { partyName: "Test", postalAddress: undefined },
			} as unknown as DataModel;
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects missing customerParty", () => {
			const model = { ...buildInvoiceDataModel(), customerParty: undefined } as unknown as DataModel;
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects empty customerParty.partyName", () => {
			const model = buildInvoiceDataModel({
				customerParty: { partyName: "" },
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects missing monetarySummary", () => {
			const model = { ...buildInvoiceDataModel(), monetarySummary: undefined } as unknown as DataModel;

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});

	describe("currency code format", () => {
		test("rejects invalid localCurrencyCode", () => {
			const model = buildInvoiceDataModel({ localCurrencyCode: "eu" });
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects localCurrencyCode with wrong length", () => {
			const model = buildInvoiceDataModel({ localCurrencyCode: "EURO" });
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});

	describe("foreign currency group", () => {
		test("rejects foreignCurrencyCode without currRate", () => {
			const model = buildInvoiceDataModel({
				foreignCurrencyCode: "USD",
				currRate: undefined,
				referenceCurrRate: 1,
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects currRate without foreignCurrencyCode", () => {
			const model = buildInvoiceDataModel({
				foreignCurrencyCode: undefined,
				currRate: 1.08,
				referenceCurrRate: undefined,
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("treats a zero currRate and referenceCurrRate as unset, like Go", () => {
			const model = buildInvoiceDataModel({
				currRate: 0,
				referenceCurrRate: 0,
			});

			expect(() => validateDataModel(model)).not.toThrow();
		});

		test("rejects invalid foreignCurrencyCode format", () => {
			const model = buildInvoiceDataModel({
				foreignCurrencyCode: "usd",
				currRate: 1.08,
				referenceCurrRate: 1,
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});

	describe("supplier postal address", () => {
		test("rejects missing streetName", () => {
			const model = buildInvoiceDataModel({
				supplierParty: {
					partyName: "Test",
					postalAddress: {
						cityName: "City",
						postalZone: "12345",
						country: "SVK",
					},
				},
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects invalid country code", () => {
			const model = buildInvoiceDataModel({
				supplierParty: {
					partyName: "Test",
					postalAddress: {
						streetName: "Street",
						cityName: "City",
						postalZone: "12345",
						country: "sk",
					},
				},
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});

	describe("invoice line choice", () => {
		test("rejects when both numberOfInvoiceLines and singleInvoiceLine are set", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: 3,
				singleInvoiceLine: { itemName: "Test" },
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects when neither numberOfInvoiceLines nor singleInvoiceLine is set", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: undefined,
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("accepts zero numberOfInvoiceLines, as the official library does", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: 0,
			});

			expect(() => validateDataModel(model)).not.toThrow();
		});

		test("rejects null singleInvoiceLine when numberOfInvoiceLines is missing", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: null as unknown as undefined,
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("accepts null singleInvoiceLine when numberOfInvoiceLines is set", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: 3,
				singleInvoiceLine: null as unknown as undefined,
			});

			expect(() => validateDataModel(model)).not.toThrow();
		});

		test.each([-1, 1.5, NaN, Infinity])("rejects numberOfInvoiceLines %p", (value) => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: value,
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});

	describe("single invoice line", () => {
		test("rejects when both itemName and itemEanCode are set", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					itemName: "Test",
					itemEanCode: "1234567890123",
				},
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects when neither itemName nor itemEanCode is set", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					invoicedQuantity: 5,
				},
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects inconsistent period dates (only from set)", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					itemName: "Test",
					periodFromDate: "20240101",
				},
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects periodFromDate after periodToDate", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					itemName: "Test",
					periodFromDate: "20240201",
					periodToDate: "20240101",
				},
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects empty itemName", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					itemName: "",
				},
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects empty itemEanCode", () => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					itemEanCode: "",
				},
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test.each([NaN, Infinity, -Infinity])("rejects invoicedQuantity %p", (value) => {
			const model = buildInvoiceDataModel({
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					itemName: "Test",
					invoicedQuantity: value,
				},
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});

	describe("tax category summaries", () => {
		test("rejects empty taxCategorySummaries", () => {
			const model = buildInvoiceDataModel({
				taxCategorySummaries: [],
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects classifiedTaxCategory > 1", () => {
			const model = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: 1.5,
					taxExclusiveAmount: 100,
					taxAmount: 15,
				}],
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects classifiedTaxCategory NaN", () => {
			const model = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: NaN,
					taxExclusiveAmount: 100,
					taxAmount: 10,
				}],
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects classifiedTaxCategory < 0", () => {
			const model = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: -0.1,
					taxExclusiveAmount: 100,
					taxAmount: 10,
				}],
			});
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("accepts classifiedTaxCategory at boundaries (0 and 1)", () => {
			const model = buildInvoiceDataModel({
				taxCategorySummaries: [
					{ classifiedTaxCategory: 0, taxExclusiveAmount: 100, taxAmount: 0 },
					{ classifiedTaxCategory: 1, taxExclusiveAmount: 100, taxAmount: 100 },
				],
			});
			expect(() => validateDataModel(model)).not.toThrow();
		});
	});

	describe("date validation", () => {
		test("rejects invalid issueDate format", () => {
			const model = buildInvoiceDataModel({ issueDate: "2024-01-15" });
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("rejects invalid taxPointDate format", () => {
			const model = buildInvoiceDataModel({ taxPointDate: "not-a-date" });
			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("accepts valid dates", () => {
			const model = buildInvoiceDataModel({
				issueDate: "20240229",
				taxPointDate: "20240229",
			});

			expect(() => validateDataModel(model)).not.toThrow();
		});

		test("treats empty optional date and foreign currency strings as unset", () => {
			const model = buildInvoiceDataModel({
				taxPointDate: "",
				foreignCurrencyCode: "",
				numberOfInvoiceLines: undefined,
				singleInvoiceLine: {
					itemName: "Test",
					periodFromDate: "",
					periodToDate: "",
				},
			});

			expect(() => validateDataModel(model)).not.toThrow();
		});
	});

	describe("all document types validate", () => {
		for (const [name, docType] of Object.entries(InvoiceDocumentType)) {
			test(`${name} passes validation`, () => {
				const model = buildInvoiceDataModel({
					documentType: docType as InvoiceDocumentType,
				});
				expect(() => validateDataModel(model)).not.toThrow();
			});
		}

		test.each([-1, 5, 1.5, NaN, undefined])("rejects invalid documentType %p", (value) => {
			const model = buildInvoiceDataModel({
				documentType: value as unknown as InvoiceDocumentType,
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});

	describe("numeric field validation", () => {
		test.each([NaN, Infinity, -Infinity])("rejects non-finite currRate %p", (value) => {
			const model = buildInvoiceDataModel({
				foreignCurrencyCode: "USD",
				currRate: value,
				referenceCurrRate: 1,
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test("reports currRate path when currRate is NaN without foreignCurrencyCode", () => {
			const model = buildInvoiceDataModel({
				currRate: NaN,
			});

			expect(() => validateDataModel(model)).toThrow(
				expect.objectContaining({ path: "currRate" }),
			);
		});

		test.each([NaN, Infinity, -Infinity])("rejects non-finite referenceCurrRate %p", (value) => {
			const model = buildInvoiceDataModel({
				foreignCurrencyCode: "USD",
				currRate: 1.08,
				referenceCurrRate: value,
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});

		test.each([NaN, Infinity, -Infinity])("rejects non-finite tax amounts %p", (value) => {
			const exclusive = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: 0.2,
					taxExclusiveAmount: value,
					taxAmount: 20,
				}],
			});
			const tax = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: 0.2,
					taxExclusiveAmount: 100,
					taxAmount: value,
				}],
			});
			const claimedExclusive = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: 0.2,
					taxExclusiveAmount: 100,
					taxAmount: 20,
					alreadyClaimedTaxExclusiveAmount: value,
				}],
			});
			const claimedTax = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: 0.2,
					taxExclusiveAmount: 100,
					taxAmount: 20,
					alreadyClaimedTaxAmount: value,
				}],
			});

			expect(() => validateDataModel(exclusive)).toThrow(ValidationError);
			expect(() => validateDataModel(tax)).toThrow(ValidationError);
			expect(() => validateDataModel(claimedExclusive)).toThrow(ValidationError);
			expect(() => validateDataModel(claimedTax)).toThrow(ValidationError);
		});

		test("accepts missing tax amounts as 0, as the official library and Go do", () => {
			const model = buildInvoiceDataModel({
				taxCategorySummaries: [{
					classifiedTaxCategory: 0.2,
					taxExclusiveAmount: undefined as unknown as number,
					taxAmount: undefined as unknown as number,
				}],
			});

			expect(() => validateDataModel(model)).not.toThrow();
		});

		test.each([NaN, Infinity, -Infinity])("rejects non-finite monetarySummary amounts %p", (value) => {
			const rounding = buildInvoiceDataModel({
				monetarySummary: { payableRoundingAmount: value },
			});
			const deposits = buildInvoiceDataModel({
				monetarySummary: { paidDepositsAmount: value },
			});

			expect(() => validateDataModel(rounding)).toThrow(ValidationError);
			expect(() => validateDataModel(deposits)).toThrow(ValidationError);
		});

		test("rejects negative currRate and referenceCurrRate", () => {
			const negativeRate = buildInvoiceDataModel({
				foreignCurrencyCode: "USD",
				currRate: -1.08,
				referenceCurrRate: 1,
			});
			const negativeRef = buildInvoiceDataModel({
				foreignCurrencyCode: "USD",
				currRate: 1.08,
				referenceCurrRate: -1,
			});

			expect(() => validateDataModel(negativeRate)).toThrow(
				expect.objectContaining({ path: "currRate" }),
			);
			expect(() => validateDataModel(negativeRef)).toThrow(
				expect.objectContaining({ path: "referenceCurrRate" }),
			);
		});

		test.each([-1, 128, 257, 1.5, NaN, Infinity])("rejects invalid paymentMeans %p", (value) => {
			const model = buildInvoiceDataModel({
				paymentMeans: value,
			});

			expect(() => validateDataModel(model)).toThrow(ValidationError);
		});
	});
});
