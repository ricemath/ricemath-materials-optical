package materialsoptical

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-materials-optical-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("Version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-materials-optical-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration or dependencies")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}

func TestTypedErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "lambda", Reason: "must be positive"}
	noValue := &NoValueError{Reason: "pole"}
	for _, tc := range []struct {
		err        error
		own, other error
		text       string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input lambda: must be positive"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: pole"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("other")) {
			t.Errorf("sentinel match for %v", wrapped)
		}
		if tc.err.Error() != tc.text {
			t.Errorf("got %q, want %q", tc.err.Error(), tc.text)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields were lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("context: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields were lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		file, header string
		rows         int
	}{
		{"exact.tsv", "function,args,error,value,x", 72},
		{"values.tsv", "function,args,error,o,scale,k,x,mono,group", 633},
		{"values_f32.tsv", "function,args,error,o,scale,k,x,mono,group", 633},
	} {
		t.Run(tc.file, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.file)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Split(tc.header, ",")) {
				t.Fatalf("unexpected table: %d rows, columns %v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatalf("column %s", name)
				}
			}
			if table.Col("missing") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

func TestFixtureReaderErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\nvalue\n", "a\tb\nx\ty\tz\n", "# comment only\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("accepted missing file")
	}
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\nx\t\r\n# tail\r\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || !reflect.DeepEqual(table.Rows, [][]string{{"x", ""}}) {
		t.Fatalf("CRLF and trailing empty field: %v, %v", table, err)
	}
}

func TestFixtureFloats(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing float")
			}
		case "bad":
			if err == nil {
				t.Fatal("accepted invalid float")
			}
		default:
			if err != nil || !ok {
				t.Fatalf("parse %s: %v", field, err)
			}
			if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
				t.Fatalf("wrong value for %s", field)
			}
		}
	}
}

func TestFixtureFloatLists(t *testing.T) {
	values, err := fixture.Floats("1.25|2.5", "|")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted list %q", field)
		}
	}
}
