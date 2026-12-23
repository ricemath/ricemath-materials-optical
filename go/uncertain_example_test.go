package materialsoptical_test

import (
	"fmt"

	materialsoptical "ricemath.com/materials-optical"
)

// The plain call and the uncertain call of docs/go.md give the same nominal value.
func ExamplePhotonEnergyEvU() {
	plain, err := materialsoptical.PhotonEnergyEv(1.55)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	measured, err := materialsoptical.PhotonEnergyEvU(materialsoptical.Measured{Value: 1.55, StdDev: 0.01})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("plain = %.10g\n", plain)
	fmt.Printf("U = %.10g +/- %.10g\n", measured.Value, measured.StdDev)
	// Output:
	// plain = 0.7998980544
	// U = 0.7998980544 +/- 0.005160632609
}
