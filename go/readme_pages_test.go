package materialsoptical

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// pageExamples returns each go block of the page that an Output text block follows, with that output.
func pageExamples(doc string) [][2]string {
	text := "\n" + doc
	fence := regexp.MustCompile("(?s)\n```(\\w*)\n(.*?\n)```\n")
	blocks := fence.FindAllStringSubmatchIndex(text, -1)
	out := make([][2]string, 0, len(blocks))
	for i := 0; i+1 < len(blocks); i++ {
		code, next := blocks[i], blocks[i+1]
		if text[code[2]:code[3]] != "go" || text[next[2]:next[3]] != "text" {
			continue
		}
		if text[code[1]:next[0]] != "\nOutput:\n" {
			continue
		}
		out = append(out, [2]string{text[code[4]:code[5]], text[next[4]:next[5]]})
	}
	return out
}

// pageProgram wraps a snippet in a main program, or returns a complete program as it is.
func pageProgram(code string) string {
	if strings.HasPrefix(code, "package main") {
		return code
	}
	body := "\t" + strings.ReplaceAll(strings.TrimSuffix(code, "\n"), "\n", "\n\t")
	return "package main\n\nimport (\n\t\"fmt\"\n\n\tmaterialsoptical \"ricemath.com/materials-optical\"\n)\n\nfunc main() {\n" + body + "\n}\n"
}

// TestReadmeExamplesRunAndMatchTheirOutput builds every example of the page in one
// temporary module, runs it and compares its output with the block after it.
func TestReadmeExamplesRunAndMatchTheirOutput(t *testing.T) {
	examples := pageExamples(readDocsFile(t, "README.md"))
	if len(examples) < 48 {
		t.Fatalf("examples: got %d, want at least 48 (two programs and 46 functions)", len(examples))
	}
	module, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	gomod := "module ex\n\ngo 1.24\n\nrequire ricemath.com/materials-optical v0.0.0\n\n" +
		"replace " + "ricemath.com/materials-optical => " + module + "\n"
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(gomod), 0o600); err != nil {
		t.Fatal(err)
	}
	for i, example := range examples {
		sub := filepath.Join(dir, "cmd", "e"+strconv.Itoa(i))
		if err := os.MkdirAll(sub, 0o750); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(sub, "main.go"), []byte(pageProgram(example[0])), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	env := append(os.Environ(), "GOFLAGS=-mod=mod -buildvcs=false", "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local", "CGO_ENABLED=0")
	build := exec.Command("go", "build", "./cmd/...")
	build.Dir, build.Env = dir, env
	if out, err := build.CombinedOutput(); err != nil {
		t.Fatalf("build failed: %v\n%s", err, out)
	}
	for i, example := range examples {
		run := exec.Command("go", "run", ".")
		run.Dir, run.Env = filepath.Join(dir, "cmd", "e"+strconv.Itoa(i)), env
		got, err := run.CombinedOutput()
		if err != nil {
			t.Errorf("example %d: %v\n%s", i, err, example[0])
			continue
		}
		if string(got) != example[1] {
			t.Errorf("example %d: got %q, want %q\n%s", i, got, example[1], example[0])
		}
	}
}

func TestReadmeNamesEveryGoFunction(t *testing.T) {
	doc := readDocsFile(t, "README.md")
	source := readDocsFile(t, "tabulated_test.go")
	_, mapping, _ := strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(t *testing.T) {")
	mapping, _, _ = strings.Cut(mapping, "\n\tpattern :=")
	names := regexp.MustCompile(`"[a-z0-9_]+":\s*([A-Z][A-Za-z0-9]+)`).FindAllStringSubmatch(mapping, -1)
	if len(names) != 46 {
		t.Fatalf("coverage map: got %d functions, want 46", len(names))
	}
	for _, name := range names {
		if !strings.Contains(doc, "\n### `"+name[1]+"`\n") {
			t.Errorf("README has no section for %s", name[1])
		}
	}
}
