# Language coverage

Each language folder of this library should have the same functions as the C header. The check
`tools/check_language_functions.py` reads the C header and compares its function names with the
source files of each language. A function that a language does not have yet is in
`tools/language_gaps/LANGUAGE.txt` (one file for each language); that list only becomes shorter. A function that a language cannot have
gets a row in the table below, with the technical reason.

| language | function | reason |
| --- | --- | --- |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| ada | uncertain_note_text | the name is Image: it turns a Note of the package Angles into text; Ada keeps the note as a record, not as a C integer code, so no code-to-text function is needed |
| excel | uncertain_note_text | the note of each output is a text cell in the result row of the uncertain functions; a cell holds the text, and no note code is passed to a sheet function |
| excel-xll | version | the add-in has one registered cell function for each C function with inputs; a cell function with no input and a constant text for it would need a registered entry in the generated lists and the wire format, |
| go | uncertain_note_text | the name is Warning.String: the note is the Warning type, not a C integer code, and its String method gives the text |
