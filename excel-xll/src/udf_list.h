/* X-macro list of the UDFs: XLL_UDF(shape, C name, Excel id, type text, argument names, help, argument help).
 * The Excel name is MATOPTICAL.<id>; the exported procedure is xll_<C name>; the C export is
 * rm_materialsoptical_<C name>. Argument help texts are separated by '|'. */
XLL_UDF(OSC, brendel_bormann, "BRENDEL_BORMANN", "QBBBBQ$", "omega,omega_p,f0,gamma0,oscillators",
        "Brendel-Bormann relative permittivity with Gaussian-broadened oscillators. Dimensionless; one row [re, im].",
        "Frequency, finite and greater than zero; all frequencies use one unit.|Plasma frequency in that unit, finite and nonnegative.|Dimensionless Drude strength, finite and nonnegative.|Damping frequency in that unit, finite and nonnegative.|Rows [f, wj, g, s]: finite strength; nonnegative resonance and damping; positive broadening, in the same unit.")
XLL_UDF(TERMS, cauchy, "CAUCHY", "QBBQ$", "lambda,a,terms",
        "Refractive index from the Cauchy power series. Dimensionless.",
        "Wavelength in the coefficient unit, finite and greater than zero.|Dimensionless constant coefficient, finite.|Rows [coefficient, exponent], both finite; coefficient units match lambda.")
XLL_UDF(C4, conrady, "CONRADY", "QBBBB$", "lambda,a,b,c",
        "Refractive index from the Conrady formula. Dimensionless.",
        "Wavelength in micrometres, finite and greater than zero.|Dimensionless constant coefficient, finite.|Coefficient in wavelength units, finite.|Coefficient in wavelength units to power 3.5, finite.")
XLL_UDF(C6, herzberger, "HERZBERGER", "QBQ$", "lambda,c",
        "Refractive index from the Herzberger formula. Dimensionless.",
        "Wavelength in micrometres, finite and greater than zero.|Six finite coefficients, row by row, with units matching lambda in micrometres.")
