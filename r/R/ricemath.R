# Public functions of the package. Each one calls the C library through .Call.

# Call the C library by function name; stop with an error of class "ricemath_error" on a bad status.
.rm_run <- function(name, args, call = sys.call(-1L)) {
  res <- .Call(C_rm_call, name, as.double(args))
  if (res$status != 0L) {
    kind <- .Call(C_rm_kind_name, as.integer(res$status %% 256L))
    msg <- paste0(name, ": ", kind, if (nzchar(res$field)) paste0(" in ", res$field) else "",
                  if (nzchar(res$reason)) paste0(" (", res$reason, ")") else "")
    stop(structure(class = c("ricemath_error", "error", "condition"),
                   list(message = msg, call = call, status = res$status, kind = kind,
                        field = res$field, reason = res$reason)))
  }
  res$values
}

# The raw call used by the tests: returns status, field and values and never signals an error.
.rm_raw <- function(name, args) .Call(C_rm_call, name, as.double(args))

# Rows of `cols` values from a matrix (one row per line) or a plain vector.
.rows <- function(x, cols, what) {
  .rm_no_measured(x, what)
  if (is.matrix(x)) {
    if (ncol(x) != cols) {
      stop(sprintf("%s must have %d columns", what, cols), call. = FALSE)
    }
    return(as.double(t(x)))
  }
  as.double(x)
}

.cplx <- function(v) complex(real = v[1], imaginary = v[2])
.d3 <- function(v) c(n = v[1], dn = v[2], d2n = v[3])
.bytes <- function(text) {
  if (!is.character(text) || length(text) != 1L || is.na(text)) {
    stop("text must be one character string", call. = FALSE)
  }
  as.double(as.integer(charToRaw(text)))
}

#' Version of the C library.
#' @return A character string.
#' @export
rm_version <- function() .Call(C_rm_version)

#' Names of the functions of the package that call the C library.
#' @return A character vector.
#' @export
rm_function_names <- function() .Call(C_rm_names)

# ---- Refractive index from a dispersion formula ----
#' @export
sellmeier <- function(lambda, a, terms) .rm_run("sellmeier", c(lambda, a, .rows(terms, 2L, "terms")))
#' @export
sellmeier2 <- function(lambda, a, terms) .rm_run("sellmeier2", c(lambda, a, .rows(terms, 2L, "terms")))
#' @export
cauchy <- function(lambda, a, terms) .rm_run("cauchy", c(lambda, a, .rows(terms, 2L, "terms")))
#' @export
conrady <- function(lambda, a, b, c) {
  if (is.object(lambda) || is.object(a) || is.object(b) || is.object(c)) return(.rm_u("conrady", list(lambda = lambda, a = a, b = b, c = c)))
  .rm_run("conrady", c(lambda, a, b, c))
}
#' @export
herzberger <- function(lambda, coefficients) .rm_run("herzberger", c(lambda, coefficients))
#' @export
gas <- function(lambda, a, terms) .rm_run("gas", c(lambda, a, .rows(terms, 2L, "terms")))
#' @export
retro <- function(lambda, coefficients) .rm_run("retro", c(lambda, coefficients))
#' @export
exotic <- function(lambda, coefficients) .rm_run("exotic", c(lambda, coefficients))
#' @export
polynomial <- function(lambda, a, terms) .rm_run("polynomial", c(lambda, a, .rows(terms, 2L, "terms")))
#' @export
formula4 <- function(lambda, coefficients) .rm_run("formula4", c(lambda, coefficients))
#' @export
evaluate <- function(formula, coefficients, lambda) .rm_run("evaluate", c(formula, lambda, coefficients))

# ---- Derivatives: n, dn/dlambda, d2n/dlambda2 ----
#' @export
sellmeier_derivatives <- function(lambda, a, terms) .d3(.rm_run("sellmeier_derivatives", c(lambda, a, .rows(terms, 2L, "terms"))))
#' @export
cauchy_derivatives <- function(lambda, a, terms) .d3(.rm_run("cauchy_derivatives", c(lambda, a, .rows(terms, 2L, "terms"))))
#' @export
conrady_derivatives <- function(lambda, a, b, c) {
  if (is.object(lambda) || is.object(a) || is.object(b) || is.object(c)) return(.rm_u("conrady_derivatives", list(lambda = lambda, a = a, b = b, c = c)))
  .d3(.rm_run("conrady_derivatives", c(lambda, a, b, c)))
}
#' @export
herzberger_derivatives <- function(lambda, coefficients) .d3(.rm_run("herzberger_derivatives", c(lambda, coefficients)))
#' @export
gas_derivatives <- function(lambda, a, terms) .d3(.rm_run("gas_derivatives", c(lambda, a, .rows(terms, 2L, "terms"))))
#' @export
retro_derivatives <- function(lambda, coefficients) .d3(.rm_run("retro_derivatives", c(lambda, coefficients)))
#' @export
exotic_derivatives <- function(lambda, coefficients) .d3(.rm_run("exotic_derivatives", c(lambda, coefficients)))
#' @export
polynomial_derivatives <- function(lambda, a, terms) .d3(.rm_run("polynomial_derivatives", c(lambda, a, .rows(terms, 2L, "terms"))))
#' @export
formula4_derivatives <- function(lambda, coefficients) .d3(.rm_run("formula4_derivatives", c(lambda, coefficients)))

# ---- Derived optical quantities ----
#' @export
group_index <- function(lambda, n, dn_dlambda) {
  if (is.object(lambda) || is.object(n) || is.object(dn_dlambda)) return(.rm_u("group_index", list(lambda = lambda, n = n, dn_dlambda = dn_dlambda)))
  .rm_run("group_index", c(lambda, n, dn_dlambda))
}
#' @export
group_velocity_dispersion <- function(lambda, d2n_dlambda2) {
  if (is.object(lambda) || is.object(d2n_dlambda2)) return(.rm_u("group_velocity_dispersion", list(lambda = lambda, d2n_dlambda2 = d2n_dlambda2)))
  .rm_run("group_velocity_dispersion", c(lambda, d2n_dlambda2))
}
#' @export
dispersion_parameter <- function(lambda, d2n_dlambda2) {
  if (is.object(lambda) || is.object(d2n_dlambda2)) return(.rm_u("dispersion_parameter", list(lambda = lambda, d2n_dlambda2 = d2n_dlambda2)))
  .rm_run("dispersion_parameter", c(lambda, d2n_dlambda2))
}
#' @export
abbe_number <- function(n_d, n_f, n_c) {
  if (is.object(n_d) || is.object(n_f) || is.object(n_c)) return(.rm_u("abbe_number", list(n_d = n_d, n_f = n_f, n_c = n_c)))
  .rm_run("abbe_number", c(n_d, n_f, n_c))
}

# ---- Conversions ----
#' @export
nk_from_permittivity <- function(eps) {
  if (is.list(eps) || is.object(eps)) {
    return(.rm_u("nk_from_permittivity", list(eps.re = eps$re, eps.im = eps$im)))
  }
  eps <- as.complex(eps)
  .cplx(.rm_run("nk_from_permittivity", c(Re(eps), Im(eps))))
}
#' @export
permittivity_from_nk <- function(n, k) {
  if (is.object(n) || is.object(k)) return(.rm_u("permittivity_from_nk", list(n = n, k = k)))
  .cplx(.rm_run("permittivity_from_nk", c(n, k)))
}
#' @export
absorption_coefficient <- function(k, lambda) {
  if (is.object(k) || is.object(lambda)) return(.rm_u("absorption_coefficient", list(k = k, lambda = lambda)))
  .rm_run("absorption_coefficient", c(k, lambda))
}
#' @export
extinction_coefficient <- function(alpha, lambda) {
  if (is.object(alpha) || is.object(lambda)) return(.rm_u("extinction_coefficient", list(alpha = alpha, lambda = lambda)))
  .rm_run("extinction_coefficient", c(alpha, lambda))
}
#' @export
photon_energy_ev <- function(lambda_um) {
  if (is.object(lambda_um)) return(.rm_u("photon_energy_ev", list(lambda_um = lambda_um)))
  .rm_run("photon_energy_ev", lambda_um)
}
#' @export
wavelength_um <- function(energy_ev) {
  if (is.object(energy_ev)) return(.rm_u("wavelength_um", list(energy_ev = energy_ev)))
  .rm_run("wavelength_um", energy_ev)
}
#' @export
wavenumber_per_cm <- function(lambda_um) {
  if (is.object(lambda_um)) return(.rm_u("wavenumber_per_cm", list(lambda_um = lambda_um)))
  .rm_run("wavenumber_per_cm", lambda_um)
}
#' @export
wavelength_from_wavenumber_um <- function(wavenumber_per_cm) {
  if (is.object(wavenumber_per_cm)) return(.rm_u("wavelength_from_wavenumber_um", list(wavenumber_per_cm = wavenumber_per_cm)))
  .rm_run("wavelength_from_wavenumber_um", wavenumber_per_cm)
}
#' @export
frequency_thz <- function(lambda_um) {
  if (is.object(lambda_um)) return(.rm_u("frequency_thz", list(lambda_um = lambda_um)))
  .rm_run("frequency_thz", lambda_um)
}
#' @export
wavelength_from_frequency_um <- function(frequency_thz) {
  if (is.object(frequency_thz)) return(.rm_u("wavelength_from_frequency_um", list(frequency_thz = frequency_thz)))
  .rm_run("wavelength_from_frequency_um", frequency_thz)
}

# ---- Permittivity models (complex result) ----
#' @export
drude <- function(omega, eps_inf, omega_p, gamma) {
  if (is.object(omega) || is.object(eps_inf) || is.object(omega_p) || is.object(gamma)) return(.rm_u("drude", list(omega = omega, eps_inf = eps_inf, omega_p = omega_p, gamma = gamma)))
  .cplx(.rm_run("drude", c(omega, eps_inf, omega_p, gamma)))
}
#' @export
tauc_lorentz <- function(energy, eps_inf, a, e0, c, eg) {
  if (is.object(energy) || is.object(eps_inf) || is.object(a) || is.object(e0) || is.object(c) || is.object(eg)) return(.rm_u("tauc_lorentz", list(energy = energy, eps_inf = eps_inf, a = a, e0 = e0, c = c, eg = eg)))
  .cplx(.rm_run("tauc_lorentz", c(energy, eps_inf, a, e0, c, eg)))
}
#' @export
lorentz <- function(omega, eps_inf, oscillators) .cplx(.rm_run("lorentz", c(omega, eps_inf, .rows(oscillators, 3L, "oscillators"))))
#' @export
drude_lorentz <- function(omega, omega_p, f0, gamma0, oscillators) .cplx(.rm_run("drude_lorentz", c(omega, omega_p, f0, gamma0, .rows(oscillators, 3L, "oscillators"))))
#' @export
brendel_bormann <- function(omega, omega_p, f0, gamma0, oscillators) .cplx(.rm_run("brendel_bormann", c(omega, omega_p, f0, gamma0, .rows(oscillators, 4L, "oscillators"))))

# ---- Tables and files ----
#' @export
interpolate_nk <- function(lambda, table) .cplx(.rm_run("interpolate_nk", c(lambda, .rows(table, 3L, "table"))))
#' @export
kk_eps1 <- function(energy, eps_inf, table) .rm_run("kk_eps1", c(energy, eps_inf, .rows(table, 2L, "table")))
#' @export
parse_tabulated <- function(text, capacity = 4096L) {
  v <- .rm_run("parse_tabulated", c(capacity, .bytes(text)))
  matrix(v[-1L], ncol = 3L, byrow = TRUE, dimnames = list(NULL, c("lambda", "n", "k")))
}
#' @export
parse_formula <- function(text) {
  v <- .rm_run("parse_formula", .bytes(text))
  count <- v[21L]
  list(formula = v[1L], range_um = v[2:3], coefficients = v[4:(3L + count)],
       references = rawToChar(as.raw(v[-(1:21)])))
}

# ---- Built-in materials (the 13 records) ----
.material_list <- function(v) {
  if (v[1L] == 0) {
    return(NULL)
  }
  n <- v[5L]
  nl <- v[6L + n]
  list(formula = v[2L], range_um = v[3:4], coefficients = v[6L:(5L + n)],
       name = rawToChar(as.raw(v[(7L + n):(6L + n + nl)])),
       references = rawToChar(as.raw(v[-(1:(6L + n + nl))])))
}
#' @export
material <- function(index) .material_list(.rm_run("material", index))
#' @export
find_material <- function(name) .material_list(.rm_run("find", .bytes(name)))
#' @export
refractive_index <- function(index, lambda_um) {
  if (is.object(lambda_um)) return(.rm_u("refractive_index", list(lambda_um = lambda_um), index))
  .rm_run("refractive_index", c(index, lambda_um))
}
