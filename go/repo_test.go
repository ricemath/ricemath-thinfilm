package thinfilm

import (
 "io/fs"
 "os"
 "path/filepath"
 "testing"
)

// repoRoot finds the module first so repository paths have one base directory.
func repoRoot(t *testing.T) string {
 t.Helper()
 dir, err := os.Getwd()
 if err != nil { t.Fatal(err) }
 for {
  if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
   return filepath.Dir(dir)
  }
  parent := filepath.Dir(dir)
  if parent == dir { t.Fatal("go.mod: module root not found") }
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
 if err != nil { repoMissing(t, rel, err) }
 return data
}

func repoDir(t *testing.T, rel string) fs.FS {
 t.Helper()
 path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
 info, err := os.Stat(path)
 if err != nil { repoMissing(t, rel, err) }
 if !info.IsDir() { t.Fatalf("%s: not a directory", rel) }
 return os.DirFS(path)
}
