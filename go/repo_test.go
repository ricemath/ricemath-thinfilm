package thinfilm

import (
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// repoRoot finds the module first so repository paths have one base directory.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod: module root not found")
		}
		dir = parent
	}
}

func repoMissing(t *testing.T, rel string, err error) {
	t.Helper()
	if !os.IsNotExist(err) || os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: %v", rel, err)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel, err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	info, err := os.Stat(path)
	if err != nil {
		repoMissing(t, rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return os.DirFS(path)
}

// TestRepoMissing checks skip and strict failure in isolated test processes.
func TestRepoMissing(t *testing.T) {
	if mode := os.Getenv("RICEMATH_MISSING_PROBE"); mode != "" {
		switch mode {
		case "file":
			repoFile(t, "missing-repository-input")
		case "dir":
			repoDir(t, "missing-repository-input")
		}
		t.Fatal("missing input accepted")
	}
	for _, mode := range []string{"file", "dir"} {
		for _, strict := range []string{"0", "1"} {
			t.Run(mode+strict, func(t *testing.T) {
				// Given missing repository input, when read, then skip or fail as configured.
				//nolint:gosec // The test executable runs only the fixed missing-input probe.
				cmd := exec.Command(os.Args[0], "-test.run=^TestRepoMissing$", "-test.v")
				cmd.Env = append(os.Environ(), "RICEMATH_MISSING_PROBE="+mode, "RICEMATH_REPO_TESTS="+strict)
				output, err := cmd.CombinedOutput()
				if strict == "1" {
					if err == nil || !strings.Contains(string(output), "--- FAIL") || !strings.Contains(string(output), "missing-repository-input") {
						t.Fatalf("strict failure: %v\n%s", err, output)
					}
				} else if err != nil || !strings.Contains(string(output), "--- SKIP") || !strings.Contains(string(output), "missing-repository-input: not in a clone of the repository") {
					t.Fatalf("optional skip: %v\n%s", err, output)
				}
			})
		}
	}
}

func TestGateFixtureCopies(t *testing.T) {
	// Given fixture copies, when the gate compares them, then differences name both files.
	source := string(repoFile(t, "tools/gate.sh"))
	start := strings.Index(source, "for copy in go/testdata/fixtures/*; do\n")
	if start < 0 {
		t.Fatal("fixture check missing")
	}
	end := strings.Index(source[start:], "\ndone")
	if end < 0 {
		t.Fatal("fixture check has no end")
	}
	script := "set -eu\nfail() { echo \"$*\" >&2; exit 1; }\n" + source[start:start+end+len("\ndone")]
	for _, different := range []bool{false, true} {
		dir := t.TempDir()
		for _, path := range []string{"go/testdata/fixtures", "tests/fixtures"} {
			if err := os.MkdirAll(filepath.Join(dir, path), 0o700); err != nil {
				t.Fatal(err)
			}
			data := "same"
			if different && path == "go/testdata/fixtures" {
				data = "different"
			}
			if err := os.WriteFile(filepath.Join(dir, path, "probe.tsv"), []byte(data), 0o600); err != nil {
				t.Fatal(err)
			}
		}
		//nolint:gosec // The script is the repository gate check under test.
		cmd := exec.Command("bash", "-c", script)
		cmd.Dir = dir
		output, err := cmd.CombinedOutput()
		if different {
			if err == nil || !strings.Contains(string(output), "go/testdata/fixtures/probe.tsv") || !strings.Contains(string(output), "tests/fixtures/probe.tsv") {
				t.Fatalf("fixture mismatch: %v\n%s", err, output)
			}
		} else if err != nil {
			t.Fatalf("equal fixtures: %v\n%s", err, output)
		}
	}
}
