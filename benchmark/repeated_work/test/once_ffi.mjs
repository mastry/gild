// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

// Stands in for values that Gild could build once, either when the module loads
// or on first use.

import { table } from "./builders.mjs";

export const digits = "[0-9]+";
export const email = "^[a-z0-9._%+-]+@[a-z0-9.-]+\\.[a-z]{2,}$";

export function compile(pattern) {
  return new RegExp(pattern);
}

export function test(regex, string) {
  return regex.test(string) ? 1 : 0;
}

export function formatter() {
  return new Intl.NumberFormat("en-GB");
}

export function formatted_length(formatter, number) {
  return formatter.format(number).length;
}

const eager_table_10_value = table(10);
export function eager_table_10() {
  return eager_table_10_value;
}

let lazy_table_10_value;
export function lazy_table_10() {
  return (lazy_table_10_value ??= table(10));
}

const eager_table_100_value = table(100);
export function eager_table_100() {
  return eager_table_100_value;
}

let lazy_table_100_value;
export function lazy_table_100() {
  return (lazy_table_100_value ??= table(100));
}

const eager_table_1000_value = table(1000);
export function eager_table_1000() {
  return eager_table_1000_value;
}

let lazy_table_1000_value;
export function lazy_table_1000() {
  return (lazy_table_1000_value ??= table(1000));
}

const eager_digits_value = compile(digits);
export function eager_digits() {
  return eager_digits_value;
}

let lazy_digits_value;
export function lazy_digits() {
  return (lazy_digits_value ??= compile(digits));
}

const eager_email_value = compile(email);
export function eager_email() {
  return eager_email_value;
}

let lazy_email_value;
export function lazy_email() {
  return (lazy_email_value ??= compile(email));
}

const eager_formatter_value = formatter();
export function eager_formatter() {
  return eager_formatter_value;
}

let lazy_formatter_value;
export function lazy_formatter() {
  return (lazy_formatter_value ??= formatter());
}
