# Given input the C library rejects, when a function is called, then R gets an error that
# can be caught and the session goes on.
test_that("a rejected input gives a ricemath_error", {
  err <- tryCatch(sellmeier(-1, 0, c(0.7, 0.07)), error = function(e) e)
  expect_s3_class(err, "ricemath_error")
  expect_gt(err$status, 0L)
  expect_true(nzchar(err$field))
  expect_match(conditionMessage(err), "sellmeier")
  expect_error(photon_energy_ev(NaN), class = "ricemath_error")
  expect_error(permittivity_from_nk(NaN, 1), class = "ricemath_error")
  expect_equal(photon_energy_ev(1), 1.239841984, tolerance = 1e-6)
})

test_that("a malformed argument list gives an error and not a crash", {
  expect_error(ricemathmaterialsoptical:::.rm_run("cauchy", c(1, 2, 3)), class = "ricemath_error")
  expect_error(sellmeier(1, 0, matrix(1, 2, 3)), "2 columns")
  expect_error(refractive_index(1e9, 1), class = "ricemath_error")
  expect_error(find_material(NA_character_), "character")
  raw <- ricemathmaterialsoptical:::.rm_raw("evaluate", c(300, 1, 1))
  expect_equal(raw$status, 100L)
  expect_equal(raw$field, "arguments")
})

# Given a function of the package, when it runs, then its result agrees with the C library.
test_that("functions return the values of the C library", {
  terms <- rbind(c(0.6961663, 0.0684043), c(0.4079426, 0.1162414), c(0.8974794, 9.896161))
  n <- sellmeier(0.6328, 0, terms)
  expect_equal(n, 1.457, tolerance = 1e-3)
  d <- sellmeier_derivatives(0.6328, 0, terms)
  expect_named(d, c("n", "dn", "d2n"))
  expect_equal(d[["n"]], n)
  z <- permittivity_from_nk(1.5, 0.1)
  expect_equal(Re(z), 1.5^2 - 0.1^2)
  expect_equal(Im(z), 2 * 1.5 * 0.1)
  back <- nk_from_permittivity(z)
  expect_equal(c(Re(back), Im(back)), c(1.5, 0.1))
  expect_equal(wavelength_um(photon_energy_ev(0.8)), 0.8)
})

test_that("the built-in materials can be listed and used", {
  m <- material(0)
  expect_type(m$name, "character")
  expect_true(nzchar(m$name))
  expect_equal(find_material(m$name)$name, m$name)
  expect_null(find_material("no such material"))
  expect_null(material(1000))
  expect_true(is.finite(refractive_index(0, mean(m$range_um))))
  expect_match(rm_version(), "^[0-9]+\\.[0-9]+")
})

test_that("tables and text are parsed", {
  t <- parse_tabulated("DATA:\n- type: tabulated nk\n  data: |\n    0.5 1.5 0.01\n    0.6 1.4 0.02\n")
  expect_equal(dim(t), c(2L, 3L))
  expect_equal(unname(t[2, "n"]), 1.4)
  z <- interpolate_nk(0.55, t)
  expect_equal(Re(z), 1.45, tolerance = 1e-9)
})
