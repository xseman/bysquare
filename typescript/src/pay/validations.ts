import { ValidationError } from "../errors.js";
import {
	isValidAmount,
	isValidBic,
	isValidCurrencyCode,
	isValidDate,
	isValidIban,
} from "../field.js";
import { Version } from "../types.js";
import {
	BankAccount,
	DataModel,
	type DirectDebit,
	type Payment,
	PaymentOptions,
	type StandingOrder,
} from "./types.js";

const ErrorMessages = {
	IBAN: "Invalid IBAN. Make sure ISO 13616 format is used.",
	BIC: "Invalid BIC. Make sure ISO 9362 format is used.",
	CurrencyCode: "Invalid currency code. Must be 3 uppercase letters (ISO 4217).",
	Date: "Invalid date. Make sure YYYYMMDD format is used.",
	Amount: "Invalid amount. Make sure it is not negative and has at most 15 characters.",
	BeneficiaryName: "Beneficiary name is required.",
} as const;

function hasStandingOrder(
	payment: Payment,
): payment is Extract<Payment, { periodicity: StandingOrder["periodicity"]; }> {
	return (payment.type & PaymentOptions.StandingOrder) !== 0;
}

function hasDirectDebit(
	payment: Payment,
): payment is Extract<Payment, { directDebitScheme?: DirectDebit["directDebitScheme"]; }> {
	return (payment.type & PaymentOptions.DirectDebit) !== 0;
}

/**
 * validates bankAccount fields:
 * - iban (ISO 13616)
 * - bic (ISO 9362)
 */
export function validateBankAccount(
	bankAccount: BankAccount,
	path: string,
): void {
	if (!isValidIban(bankAccount.iban)) {
		throw new ValidationError(ErrorMessages.IBAN, `${path}.iban`);
	}

	if (bankAccount.bic && !isValidBic(bankAccount.bic)) {
		throw new ValidationError(ErrorMessages.BIC, `${path}.bic`);
	}
}

/**
 * validate simple payment fields:
 * - amount and maxAmount (finite, not negative, at most 15 characters)
 * - currencyCode (3 uppercase letters, ISO 4217)
 * - paymentDueDate (YYYYMMDD format per v1.2 specification)
 * - bankAccounts
 *
 * @see validateBankAccount
 */
export function validateSimplePayment(
	simplePayment: Payment,
	path: string,
	version: Version = Version["1.2.0"],
): void {
	for (const [index, bankAccount] of simplePayment.bankAccounts.entries()) {
		validateBankAccount(bankAccount, `${path}.bankAccounts[${index}]`);
	}

	if (simplePayment.amount !== undefined && !isValidAmount(simplePayment.amount)) {
		throw new ValidationError(ErrorMessages.Amount, `${path}.amount`);
	}

	if (
		hasDirectDebit(simplePayment)
		&& simplePayment.maxAmount !== undefined
		&& !isValidAmount(simplePayment.maxAmount)
	) {
		throw new ValidationError(ErrorMessages.Amount, `${path}.maxAmount`);
	}

	if (!isValidCurrencyCode(simplePayment.currencyCode ?? "")) {
		throw new ValidationError(
			ErrorMessages.CurrencyCode,
			`${path}.currencyCode`,
		);
	}

	if (
		simplePayment.paymentDueDate
		&& !isValidDate(simplePayment.paymentDueDate)
	) {
		throw new ValidationError(
			ErrorMessages.Date,
			`${path}.paymentDueDate`,
		);
	}

	if (
		hasStandingOrder(simplePayment)
		&& simplePayment.lastDate
		&& !isValidDate(simplePayment.lastDate)
	) {
		throw new ValidationError(
			ErrorMessages.Date,
			`${path}.lastDate`,
		);
	}

	if (
		hasDirectDebit(simplePayment)
		&& simplePayment.validTillDate
		&& !isValidDate(simplePayment.validTillDate)
	) {
		throw new ValidationError(
			ErrorMessages.Date,
			`${path}.validTillDate`,
		);
	}

	if (version >= Version["1.2.0"] && !simplePayment.beneficiary?.name) {
		throw new ValidationError(
			ErrorMessages.BeneficiaryName,
			`${path}.beneficiary.name`,
		);
	}
}

/**
 * Validate `payments` field of dataModel.
 *
 * @see validateSimplePayment
 * @see ValidationError
 */
export function validateDataModel(
	dataModel: DataModel,
	version: Version = Version["1.2.0"],
): DataModel {
	for (const [index, payment] of dataModel.payments.entries()) {
		validateSimplePayment(payment, `payments[${index}]`, version);
	}

	return dataModel;
}
