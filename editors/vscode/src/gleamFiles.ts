/** The language a `.gleam` document should have, or `undefined` to leave it. */
export function gleamFileLanguage(options: {
  fileName: string;
  languageId: string;
  handleGleamFiles: boolean;
  gleamLanguageAvailable: boolean;
}): string | undefined {
  if (!options.fileName.endsWith(".gleam")) {
    return undefined;
  }
  if (options.handleGleamFiles) {
    return options.languageId === "gild" ? undefined : "gild";
  }
  if (options.languageId !== "gild") {
    return undefined;
  }
  // Handling was turned off: give the document back to the Gleam extension
  // if one is installed, otherwise to plain text.
  return options.gleamLanguageAvailable ? "gleam" : "plaintext";
}
