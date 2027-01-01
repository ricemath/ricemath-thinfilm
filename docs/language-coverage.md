# Language coverage

Each language folder of this library should have the same functions as the C header. The check
`tools/check_language_functions.py` reads the C header and compares its function names with the
source files of each language. A function that a language does not have yet is in
`tools/language_gaps/LANGUAGE.txt` (one file for each language); that list only becomes shorter. A function that a language cannot have
gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| ada | uncertain_note_text | the name is Image: it turns a Note of the package Angles into text; Ada keeps the note as a record, not as a C integer code, so no code-to-text function is needed |
| excel | uncertain_note_text | the note of each output is a text cell in the result row of the uncertain functions; a cell holds the text, and no note code is passed to a sheet function |
| excel-xll | version | the add-in has one registered cell function for each C function with inputs; a cell function with no input and a constant text for it would need a registered entry in the generated lists and the wire format, |
| go | uncertain_note_text | the name is Warning.String: the note is the Warning type, not a C integer code, and its String method gives the text |
