package thinfilm

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// readmeBlock is a Go code block of go/README.md and the text block after it.
type readmeBlock struct {
	code, want string
	program    bool
}

// readmeBlocks returns the program blocks of "Quick start" and the example blocks
// of the function sections. It stops at "## Technical notes".
func readmeBlocks(doc string) []readmeBlock {
	if i := strings.Index(doc, "\n## Technical notes"); i >= 0 {
		doc = doc[:i]
	}
	re := regexp.MustCompile("(?s)\n( *)```go\n([^`]*?)\n *```\n\n *(?:Its output|Printed result):\n\n *```text\n([^`]*?)\n *```")
	all := re.FindAllStringSubmatch(doc, -1)
	blocks := make([]readmeBlock, 0, len(all))
	for _, m := range all {
		undent := func(s string) string {
			lines := strings.Split(s, "\n")
			for i, l := range lines {
				lines[i] = strings.TrimPrefix(l, m[1])
			}
			return strings.Join(lines, "\n")
		}
		code := undent(m[2])
		blocks = append(blocks, readmeBlock{code: code, want: undent(m[3]), program: strings.HasPrefix(code, "package main")})
	}
	return blocks
}

func runGo(t *testing.T, dir string) string {
	t.Helper()
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=readonly", "GOPROXY=off", "GOWORK="+filepath.Join(dir, "go.work"))
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return strings.TrimSuffix(string(out), "\n")
}

func writeModule(t *testing.T, dir, name, code string) {
	t.Helper()
	root := must(filepath.Abs("."))
	gomod := "module " + name + "\n\ngo 1.24\n"
	workspace := fmt.Sprintf("go 1.24\n\nuse (\n\t.\n\t%q\n)\n", root)
	if err := os.WriteFile(filepath.Join(dir, "go.work"), []byte(workspace), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(code), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(gomod), 0o600); err != nil {
		t.Fatal(err)
	}
}

// bodyProgram joins all example bodies into one program.
func bodyProgram(bodies []readmeBlock) string {
	var prog strings.Builder
	prog.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tthinfilm \"ricemath.com/thinfilm\"\n)\n\nvar _ = thinfilm.Version\n\n")
	for i, b := range bodies {
		fmt.Fprintf(&prog, "func ex%d() {\n\t%s\n}\n\n", i, strings.ReplaceAll(b.code, "\n", "\n\t"))
	}
	prog.WriteString("func main() {\n")
	for i := range bodies {
		fmt.Fprintf(&prog, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	prog.WriteString("}\n")
	return prog.String()
}

func checkBodies(t *testing.T, bodies []readmeBlock) {
	t.Helper()
	dir := t.TempDir()
	writeModule(t, dir, "examples", bodyProgram(bodies))
	got := runGo(t, dir)
	for i, b := range bodies {
		start := fmt.Sprintf("=== %d\n", i)
		at := strings.Index(got+"\n", start)
		if at < 0 {
			t.Fatalf("no output for example %d", i)
		}
		rest := (got + "\n")[at+len(start):]
		if j := strings.Index(rest, "=== "); j >= 0 {
			rest = rest[:j]
		}
		if rest = strings.TrimSuffix(rest, "\n"); rest != b.want {
			t.Errorf("README.md example %d (%q): got %q, want %q", i, strings.SplitN(b.code, "\n", 2)[0], rest, b.want)
		}
	}
}

func TestReadmeExamplesRun(t *testing.T) {
	// Given the Go page, when each example runs, then its output equals the block after it.
	if _, err := exec.LookPath("go"); err != nil {
		t.Skip("go tool not found")
	}
	blocks := readmeBlocks(string(must(os.ReadFile("README.md"))))
	if len(blocks) < 32 {
		t.Fatalf("found %d example blocks, want at least 32", len(blocks))
	}
	var bodies []readmeBlock
	for i, b := range blocks {
		if !b.program {
			bodies = append(bodies, b)
			continue
		}
		pdir := t.TempDir()
		writeModule(t, pdir, "quickstart", b.code+"\n")
		if out := runGo(t, pdir); out != b.want {
			t.Errorf("README.md program %d: got %q, want %q", i, out, b.want)
		}
	}
	checkBodies(t, bodies)
}

func TestReadmeHasASectionForEachRootFunction(t *testing.T) {
	// Given the Go page, when its headings are read, then each root function has a section.
	doc := string(must(os.ReadFile("README.md")))
	names := []string{
		"BrewsterAngle", "CriticalAngle", "RefractionAngle", "Tristimulus", "Chromaticity", "Cielab",
		"EllipsometricAngles", "PseudoDielectric", "FilmReflection", "FilmTransmission", "FilmReflectance",
		"FilmTransmittance", "StackReflection", "StackTransmission", "StackReflectance", "StackTransmittance",
		"StackAbsorptance", "NormalIndex", "FresnelReflection", "FresnelTransmission", "InterfaceReflectance",
		"InterfaceTransmittance", "InternalTransmittance", "CascadeReflectance", "CascadeTransmittance",
		"SlabReflectance", "SlabTransmittance", "QuarterWaveThickness", "BraggReflectance", "BraggBandwidth",
	}
	for _, name := range names {
		if strings.Count(doc, "\n### `"+name+"`\n") != 1 {
			t.Errorf("README.md: want one section for %s", name)
		}
	}
}
