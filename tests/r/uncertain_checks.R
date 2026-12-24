# Offline checks of the uncertain path of the R package. Run by tests/r_uncertain.rs.
# Arguments: the folder of the data files. Each passed check prints "PASS <name>".
args <- commandArgs(trailingOnly = TRUE)
suppressMessages(library(ricemathmaterialsoptical))

pass <- function(name) cat("PASS", name, "\n")
check <- function(ok, name) {
  if (!isTRUE(ok)) stop("FAIL ", name, call. = FALSE)
  pass(name)
}

# A caller-owned uncertain number: a nominal value and one sensitivity per independent source.
lin <- function(nom, coef) structure(list(nom = nom, coef = coef), class = "lin")
source_id <- 0L
measured <- function(nom, sd) {
  source_id <<- source_id + 1L
  lin(nom, setNames(sd, paste0("s", source_id)))
}
nominal.lin <- function(x, ...) x$nom
std_dev.lin <- function(x, ...) sqrt(sum(x$coef^2))
covariance.lin <- function(x, y, ...) {
  ids <- intersect(names(x$coef), names(y$coef))
  sum(x$coef[ids] * y$coef[ids])
}
mix <- function(a, b, sign) {
  ids <- union(names(a), names(b))
  out <- setNames(numeric(length(ids)), ids)
  if (length(a)) out[names(a)] <- out[names(a)] + a
  if (length(b)) out[names(b)] <- out[names(b)] + sign * b
  out
}
Ops.lin <- function(e1, e2) {
  one <- inherits(e1, "lin")
  two <- inherits(e2, "lin")
  n1 <- if (one) e1$nom else e1
  n2 <- if (two) e2$nom else e2
  c1 <- if (one) e1$coef else NULL
  c2 <- if (two) e2$coef else NULL
  switch(.Generic,
    "+" = lin(n1 + n2, mix(c1, c2, 1)),
    "-" = lin(n1 - n2, mix(c1, c2, -1)),
    "*" = if (one && !two) lin(n1 * n2, c1 * n2) else if (two && !one) lin(n1 * n2, c2 * n1)
          else stop("product of two measured numbers is not needed here"),
    stop("operator not defined: ", .Generic))
}

# ---- Scenario: Plain R compatibility ----
check(is.numeric(conrady(0.8, 1.5, 0.01, 0.001)) && !is.object(conrady(0.8, 1.5, 0.01, 0.001)),
      "plain return type is a double")
check(identical(conrady(2.0, 1.5, 0.25, 0.0), 1.625), "plain result bits")
check(is.complex(drude(1.0, 1.0, 2.0, 1.0)), "plain complex result")
check(identical(names(conrady_derivatives(0.8, 1.5, 0.01, 0.001)), c("n", "dn", "d2n")), "plain derivative names")
err <- tryCatch(photon_energy_ev(0.0), error = function(e) e)
check(inherits(err, "ricemath_error") && identical(err$field, "lambda_um"), "plain error unchanged")
desc <- read.dcf(system.file("DESCRIPTION", package = "ricemathmaterialsoptical"))
check(!("Imports" %in% colnames(desc)), "no Imports entry")
check(!is.null(formals(conrady)) && identical(names(formals(conrady)), c("lambda", "a", "b", "c")), "plain signature")

# ---- Scenario: Mixed measured R inputs ----
rows <- readLines(file.path(args[[1]], "uncertain_reference.tsv"))
rows <- rows[!startsWith(rows, "#")][-1L]
fields <- strsplit(rows, "\t", fixed = TRUE)
used <- 0L
for (f in fields) {
  fn <- f[[1]]
  if (!endsWith(fn, "_u")) next
  fn <- sub("_u$", "", fn)
  if (fn == "refractive_index" || !exists(fn)) next
  nums <- as.double(strsplit(f[[3]], ",", fixed = TRUE)[[1]])
  sds <- as.double(strsplit(f[[4]], ",", fixed = TRUE)[[1]])
  sigma <- suppressWarnings(as.double(f[[8]]))
  if (is.na(sigma)) next
  inputs <- Map(measured, nums, sds)
  res <- if (fn == "nk_from_permittivity") {
    nk_from_permittivity(list(re = inputs[[1]], im = inputs[[2]]))
  } else {
    do.call(fn, inputs)
  }
  comp <- as.integer(f[[5]]) + 1L
  out <- if (inherits(res, "uncertain_fields")) unclass(res)[[comp]] else res
  tol <- max(as.double(f[[9]]) * sigma, 1e-13)
  ref_value <- as.double(f[[6]])
  check(abs(nominal(out) - ref_value) <= 1e-9 * max(1, abs(ref_value)),
        paste("nominal", fn, comp))
  check(abs(std_dev(out) - sigma) <= tol, paste("std_dev", fn, comp))
  used <- used + 1L
}
check(used >= 10L, "reference rows were used")
# Exact inputs: a measured input with a zero standard deviation gives zero; plain inputs mix freely.
z <- group_index(measured(0.8, 0), 1.5, -0.1)
check(std_dev(z) == 0 && nominal(z) == group_index(0.8, 1.5, -0.1), "all-exact inputs give zero")
mixed <- group_index(0.8, measured(1.5, 1e-4), -0.1)
check(abs(std_dev(mixed) - 1e-4) < 1e-12, "plain and measured mixed")
# Temperature uncertainty as a difference of two measured numbers.
t1 <- measured(300, 0.5)
dt <- t1 - 295
check(abs(std_dev(dt) - 0.5) < 1e-15 && nominal(dt) == 5, "difference keeps the uncertainty")
check(abs(nominal(refractive_index(0L, measured(0.6, 0.001))) - refractive_index(0L, 0.6)) < 1e-12,
      "material index with measured wavelength")

# ---- Scenario: R correlation survives composition ----
x <- measured(0.8, 1e-4)
d <- group_index(x, 1.5, -0.1) - group_index(x, 1.5, -0.1)
check(std_dev(d) == 0, "same input reused cancels")
a <- measured(0.8, 1e-4)
f1 <- photon_energy_ev(a)
f2 <- photon_energy_ev(a)
combined <- f1 - f2 + wavelength_um(photon_energy_ev(a))
check(std_dev(combined) < 1e-12 + std_dev(f1), "composition keeps correlation")
grad <- (photon_energy_ev(0.8 + 1e-6) - photon_energy_ev(0.8 - 1e-6)) / 2e-6
check(abs(std_dev(f1) - abs(grad) * 1e-4) < 1e-8 * abs(grad), "single input standard deviation")
p <- measured(1.5, 1e-4)
q <- p * 1 + 0
r1 <- group_index(0.8, p, -0.1)
r2 <- group_index(0.8, q, -0.1)
check(abs(std_dev(r1 - r2)) < 1e-15, "covariance of related inputs is honoured")

# ---- Scenario: R warnings errors and unavailable fields ----
caught <- NULL
invisible(withCallingHandlers(photon_energy_ev(measured(1, 0.6)),
                              near_limit = function(w) {
                                caught <<- w
                                invokeRestart("muffleWarning")
                              }))
check(inherits(caught, "near_limit") && grepl("lambda_um", conditionMessage(caught)), "near_limit warning names input")
err <- tryCatch(photon_energy_ev(measured(-1, 0.1)), error = function(e) e)
check(inherits(err, "ricemath_error") && identical(err$field, "lambda_um"), "C error names the input")
nominal.badsd <- function(x, ...) 1
std_dev.badsd <- function(x, ...) -0.1
err <- tryCatch(photon_energy_ev(structure(list(), class = "badsd")), error = function(e) e)
check(inherits(err, "ricemath_error"), "invalid standard deviation is an error")
err <- tryCatch(nk_from_permittivity(list(re = measured(0, 0.1), im = measured(0, 0.1))), error = function(e) e)
check(inherits(err, "ricemath_error") && grepl("unavailable", conditionMessage(err)),
      "wholly unavailable result is an error")
shown <- capture.output(print(structure(list(re = 1, im = NA_real_), unavailable = list(im = "reason text"),
                                        class = "uncertain_fields")))
check(any(grepl("unavailable: reason text", shown)), "printing shows unavailable fields")

# ---- Scenario: R batch boundary and Fourier naming ----
err <- tryCatch(sellmeier(0.6, 0, list(measured(0.7, 0.01), 0.07)), error = function(e) e)
check(inherits(err, "ricemath_type_error"), "batch array rejects measured numbers")
err <- tryCatch(conrady(c(0.6, 0.7), 1.5, 0.01, 0.001), error = function(e) e)
check(inherits(err, "ricemath_error"), "plain vector stays an error")
err <- tryCatch(conrady(structure(list(nom = c(1, 2), coef = c(s = 1)), class = "lin"), 1.5, 0.01, 0.001),
                error = function(e) e)
check(inherits(err, "ricemath_type_error"), "array inside a measured object is a type error")
check(!any(grepl("fourier", rm_function_names(), ignore.case = TRUE)), "no Fourier function in this package")
cat("DONE\n")
