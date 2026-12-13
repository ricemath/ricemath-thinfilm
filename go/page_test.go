package thinfilm

import (
	"bytes"
	"context"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"os/exec"
	"regexp"
	"strings"
	"testing"
	"time"
)

func TestGoUserPageFunctions(t *testing.T) {
	// Given the public optical API, when the page is read, then each function has a complete section.
	doc := string(must(os.ReadFile("README.md")))
	for _, module := range []string{"angles", "color", "ellipsometry", "film", "incoherent", "interface", "quarterwave", "stack"} {
		file := must(parser.ParseFile(token.NewFileSet(), module+".go", nil, 0))
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || !fn.Name.IsExported() {
				continue
			}
			head := "### " + fn.Name.Name + "\n"
			if strings.Count(doc, head) != 1 {
				t.Errorf("want one section for %s", fn.Name.Name)
				continue
			}
			section := strings.SplitN(strings.SplitN(doc, head, 2)[1], "\n##", 2)[0]
			for _, label := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
				if !strings.Contains(section, "**"+label+":**") {
					t.Errorf("%s: missing %s", fn.Name.Name, label)
				}
			}
			if !strings.Contains(doc, "](#"+strings.ToLower(fn.Name.Name)+")") {
				t.Errorf("missing index link for %s", fn.Name.Name)
			}
		}
	}
}

func TestGoUserPageExamples(t *testing.T) {
	// Given all executable page blocks, when Go runs them, then their output matches the following text blocks.
	doc := string(must(os.ReadFile("README.md")))
	blocks := regexp.MustCompile("(?s)```go\\n([^`]*?)\\n```\\n\\n```text\\n([^`]*?)\\n```").FindAllStringSubmatch(doc, -1)
	if len(blocks) != 60 {
		t.Fatalf("got %d executable examples, want 60", len(blocks))
	}
	var source strings.Builder
	source.WriteString("package main\nimport (\"fmt\"; thinfilm \"github.com/ricemath/ricemath-thinfilm-rust/go\")\nfunc main() {\n")
	var want strings.Builder
	var programs [][2]string
	for i, block := range blocks {
		code := block[1]
		if strings.HasPrefix(code, "package main\n") {
			programs = append(programs, [2]string{code, block[2] + "\n"})
			continue
		}
		fmt.Fprintf(&source, "fmt.Println(\"example %d\")\nfunc() {\n%s\n}()\n", i, code)
		fmt.Fprintf(&want, "example %d\n%s\n", i, block[2])
	}
	source.WriteString("}\n")
	programs = append(programs, [2]string{source.String(), want.String()})
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	for _, program := range programs {
		runGoPageProgram(ctx, t, program[0], program[1])
	}
}

func runGoPageProgram(ctx context.Context, t *testing.T, source, want string) {
	t.Helper()
	folder := t.TempDir()
	module := must(os.Getwd())
	mod := fmt.Sprintf("module pageexample\n\ngo 1.24\nrequire github.com/ricemath/ricemath-thinfilm-rust/go v0.0.0\nreplace github.com/ricemath/ricemath-thinfilm-rust/go => %q\n", module)
	root, err := os.OpenRoot(folder)
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if err := root.Close(); err != nil {
			t.Error(err)
		}
	}()
	writeGoPageFile(t, root, "go.mod", mod)
	writeGoPageFile(t, root, "main.go", source)
	cmd := exec.CommandContext(ctx, "go", "run", "main.go")
	cmd.Dir = folder
	cmd.Env = append(os.Environ(), "GOPROXY=off", "GOTOOLCHAIN=local", "GOWORK=off", "GOFLAGS=-p=2")
	var stdout, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &stdout, &stderr
	if err := cmd.Run(); err != nil {
		t.Fatalf("page examples: %v\n%s", err, &stderr)
	}
	if stdout.String() != want {
		t.Fatalf("page output differs\ngot:\n%swant:\n%s", &stdout, want)
	}
}

func TestGoUserPageLayout(t *testing.T) {
	// Given the user page, when read in order, then setup precedes functions and the footer ends the page.
	doc := string(must(os.ReadFile("README.md")))
	last := -1
	for _, heading := range []string{"# thinfilm, for Go", "**Languages:**", "Many things have a very thin coating:", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes", "<!-- user-page -->"} {
		at := strings.Index(doc, heading)
		if at <= last {
			t.Errorf("missing or misplaced %s", heading)
		}
		last = at
	}
	if !strings.HasSuffix(strings.TrimSpace(doc), "<!-- user-page -->") {
		t.Error("footer must end the page")
	}
	links := regexp.MustCompile("(?s)```.*?```|`[^`]*`").ReplaceAllString(doc, "")
	for _, link := range regexp.MustCompile(`\]\(([^)]+)\)`).FindAllStringSubmatch(links, -1) {
		if !strings.HasPrefix(link[1], "https://") && !strings.HasPrefix(link[1], "#") {
			t.Errorf("relative link: %s", link[1])
		}
	}
	for _, fact := range []string{"go 1.24", "go get", "errors.Is", "errors.As", "justanyone.com", "Copyright (c) 2026 Kevin J. Rice", "MIT licence", "Apache Licence 2.0"} {
		if !strings.Contains(strings.ToLower(doc), strings.ToLower(fact)) {
			t.Errorf("missing user fact: %s", fact)
		}
	}
}

func writeGoPageFile(t *testing.T, root *os.Root, name, body string) {
	t.Helper()
	file, err := root.OpenFile(name, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o600)
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if err := file.Close(); err != nil {
			t.Error(err)
		}
	}()
	if _, err := file.WriteString(body); err != nil {
		t.Fatal(err)
	}
}
