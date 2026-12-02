package thinfilm

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

const docsOutputMarker = "<!-- expected output of go/example_test.go -->"

func readGoDoc(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// checkGoDocExamples reports document line numbers so output drift is easy to fix.
func checkGoDocExamples(doc, source string) error {
	marked := regexp.MustCompile(`(?s)\t// docs:start\n(.*?)\n\t// docs:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)`)
	examples := marked.FindAllStringSubmatch(source, -1)
	if len(examples) != 2 {
		return fmt.Errorf("example_test.go: got %d marked examples, want 2", len(examples))
	}
	var outputs []string
	for _, example := range examples {
		code := strings.ReplaceAll("\n"+example[1], "\n\t", "\n")[1:]
		if !strings.Contains(doc, "```go\n"+code+"\n```") {
			return fmt.Errorf("docs/go.md: missing marked Go block starting %q", strings.Split(code, "\n")[0])
		}
		for _, line := range strings.Split(strings.TrimSuffix(example[2], "\n"), "\n") {
			outputs = append(outputs, strings.TrimPrefix(line, "\t// "))
		}
	}
	prefix := docsOutputMarker + "\n\n```text\n"
	start := strings.Index(doc, prefix)
	if start < 0 || strings.Count(doc, docsOutputMarker) != 1 {
		return fmt.Errorf("docs/go.md: want one expected output marker followed by a text block")
	}
	start += len(prefix)
	end := strings.Index(doc[start:], "\n```")
	if end < 0 {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	actual := strings.Split(doc[start:start+end], "\n")
	lineNumber := strings.Count(doc[:start], "\n") + 1
	for i, want := range outputs {
		if i >= len(actual) {
			return fmt.Errorf("docs/go.md:%d: missing output line %q", lineNumber+i, want)
		}
		if actual[i] != want {
			return fmt.Errorf("docs/go.md:%d: output got %q, want %q", lineNumber+i, actual[i], want)
		}
	}
	if len(actual) != len(outputs) {
		return fmt.Errorf("docs/go.md:%d: unexpected extra output", lineNumber+len(outputs))
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	// Given the document and examples, when compared, then code and output agree.
	doc := readGoDoc(t)
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	if err := checkGoDocExamples(doc, string(source)); err != nil {
		t.Fatal(err)
	}
	// Given changed output, when compared, then report the offending document line.
	start := strings.Index(doc, docsOutputMarker+"\n\n```text\n") + len(docsOutputMarker+"\n\n```text\n")
	line := strings.Count(doc[:start], "\n") + 1
	changed := doc[:start] + "changed " + doc[start:]
	err = checkGoDocExamples(changed, string(source))
	if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("docs/go.md:%d:", line)) {
		t.Fatalf("changed output must name line %d, got %v", line, err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	// Given the existing port map, when read, then every function has a document entry.
	doc := readGoDoc(t)
	file, err := parser.ParseFile(token.NewFileSet(), "ellipsometry_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			indexed, ok := entry.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := indexed.X.(*ast.Ident)
			if !ok {
				return true
			}
			count++
			if !strings.Contains(doc, "`"+name.Name+"`") {
				t.Errorf("docs/go.md: missing function %s", name.Name)
			}
			return true
		})
	}
	if count != 58 {
		t.Errorf("port map yielded %d functions, want 58", count)
	}
}
