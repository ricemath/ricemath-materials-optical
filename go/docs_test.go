package materialsoptical

import (
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// docsExampleProblems checks the marked examples without changing either file.
func docsExampleProblems(doc, source string) []string {
	pattern := regexp.MustCompile(`(?ms)^func (Example\w*)\(\) \{\n\t// docs:start\n(.*?)\t// docs:end\n\n\t// Output:\n((?:\t//[^\n]*\n)+)`)
	examples := pattern.FindAllStringSubmatch(source, -1)
	problems := make([]string, 0)
	if len(examples) != 2 {
		problems = append(problems, fmt.Sprintf("marked examples: got %d, want 2", len(examples)))
	}
	var outputs strings.Builder
	for _, example := range examples {
		code := strings.TrimPrefix(strings.ReplaceAll(example[2], "\n\t", "\n"), "\t")
		if !strings.Contains(doc, "```go\n"+code+"```\n") {
			problems = append(problems, example[1]+": marked code missing from go block")
		}
		for _, line := range strings.Split(strings.TrimSuffix(example[3], "\n"), "\n") {
			outputs.WriteString(strings.TrimPrefix(line, "\t// "))
			outputs.WriteByte('\n')
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, after, found := strings.Cut(doc, marker)
	got, _, closed := strings.Cut(after, "```\n")
	if !found || !closed {
		return append(problems, "missing expected output text block")
	}
	wantLines := strings.Split(strings.TrimSuffix(outputs.String(), "\n"), "\n")
	gotLines := strings.Split(strings.TrimSuffix(got, "\n"), "\n")
	for i, want := range wantLines {
		if i >= len(gotLines) {
			problems = append(problems, fmt.Sprintf("output line %d: missing; want %q", i+1, want))
		} else if gotLines[i] != want {
			problems = append(problems, fmt.Sprintf("output line %d: got %q, want %q", i+1, gotLines[i], want))
		}
	}
	if len(gotLines) > len(wantLines) {
		problems = append(problems, "unexpected extra output lines")
	}
	return problems
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "example_test.go")
	for _, problem := range docsExampleProblems(doc, source) {
		t.Error(problem)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "tabulated_test.go")
	_, mapping, found := strings.Cut(source, "func TestEveryRustFunctionHasAGoFunction(t *testing.T) {")
	if !found {
		t.Fatal("missing Rust-to-Go coverage map")
	}
	mapping, _, _ = strings.Cut(mapping, "\n\tpattern :=")
	names := regexp.MustCompile(`"[a-z0-9_]+":\s*([A-Z][A-Za-z0-9]+)`).FindAllStringSubmatch(mapping, -1)
	if len(names) != 46 {
		t.Fatalf("coverage map: got %d functions, want 46", len(names))
	}
	for _, name := range names {
		if !strings.Contains(doc, "`"+name[1]+"`") {
			t.Errorf("document missing Go function %s", name[1])
		}
	}
}

func TestDocsGoReportsChangedOutputLine(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "example_test.go")
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, found := strings.Cut(doc, marker)
	if !found {
		t.Fatal("missing output marker")
	}
	line, _, _ := strings.Cut(after, "\n")
	changed := before + marker + strings.Replace(after, line, "changed output", 1)
	problems := docsExampleProblems(changed, source)
	if len(problems) != 1 || !strings.Contains(problems[0], `output line 1: got "changed output"`) {
		t.Fatalf("changed output must name its line: %v", problems)
	}
}
