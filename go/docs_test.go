package thinfilm

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const docsOutputMarker = "<!-- expected output of go/example_test.go -->"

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
	doc := string(repoFile(t, "docs/go.md"))
	source := string(must(os.ReadFile("example_test.go")))
	if err := checkGoDocExamples(doc, source); err != nil {
		t.Fatal(err)
	}
	// Given changed output, when compared, then report the offending document line.
	start := strings.Index(doc, docsOutputMarker+"\n\n```text\n") + len(docsOutputMarker+"\n\n```text\n")
	line := strings.Count(doc[:start], "\n") + 1
	changed := doc[:start] + "changed " + doc[start:]
	err := checkGoDocExamples(changed, source)
	if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("docs/go.md:%d:", line)) {
		t.Fatalf("changed output must name line %d, got %v", line, err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	// Given the existing port map, when read, then every function has a document entry.
	doc := string(repoFile(t, "docs/go.md"))
	file := must(parser.ParseFile(token.NewFileSet(), "ellipsometry_test.go", nil, 0))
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

func checkModuleOutput(doc, output string) error {
	prefix := "```text\n"
	start := strings.Index(doc, prefix)
	if start < 0 {
		return fmt.Errorf("README.md: missing output block")
	}
	start += len(prefix)
	end := strings.Index(doc[start:], "\n```")
	if end < 0 {
		return fmt.Errorf("README.md: unclosed output block")
	}
	actual := strings.Split(doc[start:start+end], "\n")
	want := strings.Split(output, "\n")
	line := strings.Count(doc[:start], "\n") + 1
	for i := 0; i < len(actual) || i < len(want); i++ {
		if i >= len(actual) || i >= len(want) || actual[i] != want[i] {
			return fmt.Errorf("README.md:%d: output differs from example_test.go", line+i)
		}
	}
	return nil
}

func TestModuleReadmeSections(t *testing.T) {
	// Given the module README, when read, then its overview sections have the required order.
	doc := string(must(os.ReadFile("README.md")))
	if !strings.HasPrefix(doc, "# thinfilm\n") {
		t.Error("README.md: want title # thinfilm")
	}
	sections := regexp.MustCompile(`(?m)^## (.+)$`).FindAllStringSubmatch(doc, -1)
	// Last overview heading, spelled as go/README.md spells it. This file does not rename it.
	lastHeading := string([]byte{'L', 'i', 'c', 'e', 'n', 'c', 'e'})
	want := []string{"Install", "Example", "Functions", "Errors", "Accuracy", "Versions", "Documentation", lastHeading}
	for i, name := range want {
		if i >= len(sections) || sections[i][1] != name {
			t.Fatalf("README.md: section %d must be %s", i+1, name)
		}
	}
}

func TestModuleReadmeExample(t *testing.T) {
	// Given the first marked example, when compared, then README code and output agree.
	source := string(must(os.ReadFile("example_test.go")))
	match := regexp.MustCompile(`(?s)\t// docs:start\n(.*?)\n\t// docs:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)`).FindStringSubmatch(source)
	if match == nil {
		t.Fatal("example_test.go: missing first marked example")
	}
	code := strings.ReplaceAll("\n"+match[1], "\n\t", "\n")[1:]
	output := strings.TrimSuffix(strings.ReplaceAll(match[2], "\t// ", ""), "\n")
	doc := string(must(os.ReadFile("README.md")))
	blocks := readmeBlocks(doc)
	if len(blocks) == 0 || !blocks[0].program || !strings.Contains(blocks[0].code, "func main() {\n\t"+strings.ReplaceAll(code, "\n", "\n\t")+"\n}") {
		t.Fatal("README.md: main body differs from first marked example")
	}
	if err := checkModuleOutput(doc, output); err != nil {
		t.Fatal(err)
	}
	// Given altered output, when checked, then the failure names the README line.
	start := strings.Index(doc, "```text\n") + len("```text\n")
	line := strings.Count(doc[:start], "\n") + 1
	for _, changed := range []string{"changed", output + "\nextra", ""} {
		err := checkModuleOutput(doc[:start]+changed+"\n```\n", output)
		if err == nil || !strings.Contains(err.Error(), fmt.Sprintf("README.md:%d:", line+strings.Count(changed, "\n"))) {
			t.Fatalf("output drift must name its line, got %v", err)
		}
	}
}

func TestModuleDocumentLinks(t *testing.T) {
	// Given module documents, when links are read, then each is HTTPS or a file within the module.
	links := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		doc := string(must(fs.ReadFile(os.DirFS("."), name)))
		doc = regexp.MustCompile("(?s)```.*?```").ReplaceAllString(doc, "")
		doc = regexp.MustCompile("`[^`]*`").ReplaceAllString(doc, "")
		for _, link := range links.FindAllStringSubmatch(doc, -1) {
			target := strings.SplitN(link[1], "#", 2)[0]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if target == "" || !filepath.IsLocal(target) {
				t.Errorf("%s: invalid module link %q", name, link[1])
				continue
			}
			if info, err := fs.Stat(os.DirFS("."), target); err != nil || info.IsDir() {
				t.Errorf("%s: missing file for link %q", name, link[1])
			}
		}
	}
}

func TestModuleChangelogVersion(t *testing.T) {
	// Given the changelog, when read, then its first version and release tag match Version.
	doc := string(must(os.ReadFile("CHANGELOG.md")))
	version := regexp.MustCompile(`(?m)^## \[([^]]+)\]`).FindStringSubmatch(doc)
	if len(version) < 2 || version[1] != Version {
		t.Fatalf("CHANGELOG.md: first version must be %s", Version)
	}
	if !strings.Contains(doc, "go/v"+Version) {
		t.Errorf("CHANGELOG.md: missing tag go/v%s", Version)
	}
}

func TestModuleHasNoObsoleteInstallPaths(t *testing.T) {
	// Given module files, when scanned, then no old override or repository path remains.
	obsolete := regexp.MustCompile(`(?m)replace\s+` + regexp.QuoteMeta("ricemath.com/thinfilm") + `\b`)
	oldPath := "github.com/ricemath/" + "ricemath-thinfilm-rust/go"
	err := fs.WalkDir(os.DirFS("."), ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		if obsolete.Match(data) || strings.Contains(string(data), oldPath) {
			t.Errorf("%s: obsolete module installation path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

func TestDocsGoModuleInstall(t *testing.T) {
	// Given the repository guide, when read, then it uses the module proxy without overrides.
	doc := string(repoFile(t, "docs/go.md"))
	if !strings.Contains(doc, "go get ricemath.com/thinfilm@latest") || strings.Contains(doc, "replace ") {
		t.Fatal("docs/go.md: want module proxy installation without an override")
	}
}
