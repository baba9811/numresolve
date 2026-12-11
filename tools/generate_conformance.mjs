// Use an external formatter as the oracle for syntax, not for parsed values.
const locales = [
  ["en-US", "en-US"], ["en-GB", "en-GB"], ["de-DE", "de-DE"],
  ["fr-FR", "fr-FR"], ["ko-KR", "ko-KR"], ["ja-JP", "ja-JP"],
  ["zh-CN", "zh-CN"], ["zh-TW", "zh-TW"], ["en-IN", "en-IN"],
  ["hi-IN", "hi-IN"], ["ar-EG", "ar-EG"], ["pt-BR", "pt-BR"],
  ["hi-IN", "hi-IN-u-nu-deva"], ["ar-EG", "ar-EG-u-nu-latn"],
  ["ja-JP", "ja-JP-u-nu-fullwide"],
];

// Quarter increments are exact in binary floating point and in USD.
const quarters = [
  0, 1, 2, 3, 4, 7, 40, 99, 399, 400, 999, 3999, 4000, 4001,
  4938, 39999, 40000, 399999, 400000, 400001, 4938271, 3999999,
  4000000, 39999999, 40000000, 4938271605,
];
console.log("# Generated with Node " + process.versions.node +
  ", ICU " + process.versions.icu + ", CLDR " + process.versions.cldr);
console.log("# locale\tformat\texpected canonical decimal\tinput");
const rows = new Set();
for (const [locale, tag] of locales) {
  for (const [kind, options] of [
    ["number", { maximumFractionDigits: 3, signDisplay: "always" }],
    ["percent", { style: "percent", maximumFractionDigits: 3 }],
    ["USD", { style: "currency", currency: "USD", currencyDisplay: "code" }],
    ["USD", { style: "currency", currency: "USD", currencyDisplay: "code", currencySign: "accounting" }],
  ]) {
    const formatter = new Intl.NumberFormat(tag, options);
    for (const quarter of quarters) {
      for (const sign of quarter === 0 ? [1] : [1, -1]) {
        const value = sign * quarter / 4;
        rows.add([locale, kind, String(value), formatter.format(value)].join("\t"));
      }
    }
  }
}
for (const row of rows) console.log(row);
