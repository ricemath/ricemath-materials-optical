package materialsoptical

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, e := os.Stat(filepath.Join(dir, "go.mod")); e == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// repoPath returns the path of rel (from the repository root) or stops the test.
// A missing path is a fault when RICEMATH_REPO_TESTS is 1, else the test is skipped.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found (%v)", path, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads a file of the repository, outside go/.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return data
}

// repoDir opens a folder of the repository, outside go/.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

func TestRepoPathMissingFileFailsOrSkips(t *testing.T) {
	t.Setenv("RICEMATH_REPO_TESTS", "")
	t.Run("skip", func(t *testing.T) {
		repoFile(t, "no/such/file.txt")
		t.Fatal("must skip")
	})
	if !t.Run("present", func(t *testing.T) {
		if len(repoFile(t, "Cargo.toml")) == 0 {
			t.Fatal("empty file")
		}
		if repoDir(t, "tests") == nil {
			t.Fatal("no folder")
		}
	}) {
		t.Fatal("present repository file failed")
	}
}
