# Language coverage

Each language folder of this library should have the same functions as the C header. The check
`tools/check_language_functions.py` reads the C header and compares its function names with the
source files of each language. A function that a language does not have yet is in
`tools/language_gaps/LANGUAGE.txt` (one file for each language); that list only becomes shorter. A function that a language cannot have
gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
