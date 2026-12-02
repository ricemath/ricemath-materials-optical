package materialsoptical

import (
	"errors"
	"math"
	"testing"
)

func bbModel[T Float](a []T, _ string) (out[T], error) {
	flat := a[4:]
	if len(a) == 9 {
		if !isFinite(a[4]) {
			panic("unexpected invalid retained strength")
		}
		flat = a[5:]
	}
	z, err := BrendelBormann(a[0], a[1], a[2], a[3], rowsOf[T, [4]T](flat))
	return pair(z), err
}

func replayBB[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t, "brendel_bormann", bbModel[T])
	t.Logf("replay: %+v", r)
	if r.Rows != 28 || r.ErrorRows != 16 || r.XRows != 12 {
		t.Fatal(r)
	}
}
func TestBrendelBormannReplayF64(t *testing.T) { replayBB[float64](t) }
func TestBrendelBormannReplayF32(t *testing.T) { replayBB[float32](t) }

func TestBrendelBormannInvalidRowLayoutPreservesOscillatorFields(t *testing.T) {
	for _, bad := range [][4]float64{{0.5, 2, 0.1, 0}, {0.5, -2, 0.1, 0.3}, {math.NaN(), 2, 0.1, 0.3}, {0.5, 2, -0.1, 0.3}} {
		a := append([]float64{1, 2, 0, 0, 0.5}, bad[:]...)
		_, err := bbModel(a, "")
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != "oscillators" {
			t.Fatal(err)
		}
	}
	got, err := bbModel([]float64{1, 2, 0, 0, 0.5, 0.7, 2, 0.1, 0.3}, "")
	want, e := BrendelBormann(1.0, 2, 0, 0, [][4]float64{{0.7, 2, 0.1, 0.3}})
	if err != nil || e != nil || got.Values[0] != want.Re || got.Values[1] != want.Im {
		t.Fatal(got, err, e)
	}
}
