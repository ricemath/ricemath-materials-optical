# Caller-owned uncertain numbers for the scoped functions.
#
# An argument is measured when its class has the S3 methods nominal() and std_dev(), which the
# caller defines. This file imports nothing: the result is value + sum(g * (x - nominal(x))),
# computed with the caller's own operators. A class may add covariance(x, y) to pass correlations.
# A plain numeric call never reaches this file.

#' Nominal value of a measured number; the caller adds a method for the class.
#' @export
nominal <- function(x, ...) UseMethod("nominal")

#' Standard deviation of a measured number; the caller adds a method for the class.
#' @export
std_dev <- function(x, ...) UseMethod("std_dev")

#' Covariance of two measured numbers; an optional method of the class of the first.
#' @export
covariance <- function(x, y, ...) UseMethod("covariance")

.rm_has_method <- function(generic, x) {
  for (cls in class(x)) {
    if (!is.null(utils::getS3method(generic, cls, optional = TRUE))) {
      return(TRUE)
    }
  }
  FALSE
}

# TRUE when x is a classed object with the accessors nominal() and std_dev().
.rm_is_measured <- function(x) {
  is.object(x) && .rm_has_method("nominal", x) && .rm_has_method("std_dev", x)
}

.rm_type_error <- function(message, call = NULL) {
  stop(structure(class = c("ricemath_type_error", "ricemath_error", "error", "condition"),
                 list(message = message, call = call, status = 101L, kind = "type_error",
                      field = "", reason = message)))
}

# Batch arrays take plain numbers only.
.rm_no_measured <- function(x, what) {
  if (.rm_is_measured(x) || (is.list(x) && any(vapply(x, .rm_is_measured, logical(1))))) {
    .rm_type_error(sprintf("%s: a batch array takes plain numbers; use one call per uncertain value", what))
  }
}

.rm_read <- function(label, x) {
  if (.rm_is_measured(x)) {
    nom <- nominal(x)
    sd <- std_dev(x)
    if (length(nom) != 1L || length(sd) != 1L || !is.numeric(nom) || !is.numeric(sd)) {
      .rm_type_error(sprintf("input %s: nominal and std_dev must be single numbers; arrays are not accepted", label))
    }
    return(list(nominal = as.double(nom), sd = as.double(sd), measured = TRUE))
  }
  if (is.object(x) || !is.numeric(x) || length(x) != 1L) {
    .rm_type_error(sprintf("input %s: expected a number or a measured value", label))
  }
  list(nominal = as.double(x), sd = 0, measured = FALSE)
}

# Row-major correlation matrix when correlated inputs are found, else NULL.
.rm_correlations <- function(values, reads) {
  count <- length(values)
  m <- diag(count)
  found <- FALSE
  for (i in seq_len(count - 1L)) {
    for (j in (i + 1L):count) {
      if (!(reads[[i]]$measured && reads[[j]]$measured && reads[[i]]$sd > 0 && reads[[j]]$sd > 0)) {
        next
      }
      if (identical(values[[i]], values[[j]])) {
        m[i, j] <- m[j, i] <- 1
        found <- TRUE
      } else if (.rm_has_method("covariance", values[[i]])) {
        r <- as.double(covariance(values[[i]], values[[j]])) / (reads[[i]]$sd * reads[[j]]$sd)
        m[i, j] <- m[j, i] <- r
        found <- found || r != 0
      }
    }
  }
  if (found) as.double(t(m)) else NULL
}

.rm_outputs <- list(
  permittivity_from_nk = c("re", "im"), nk_from_permittivity = c("re", "im"),
  drude = c("re", "im"), tauc_lorentz = c("re", "im"),
  conrady_derivatives = c("n", "dn", "d2n")
)

# The uncertain path of a scoped function: `args` is the named list of its inputs.
.rm_u <- function(name, args, material = -1L) {
  labels <- names(args)
  values <- unname(args)
  reads <- Map(.rm_read, labels, values)
  nominal_v <- vapply(reads, function(r) r$nominal, double(1))
  sd_v <- vapply(reads, function(r) r$sd, double(1))
  corr <- if (length(values) > 1L) .rm_correlations(values, reads) else NULL
  res <- .Call(C_rm_propagate, name, nominal_v, sd_v, corr, as.integer(material))
  count <- length(values)
  if (res$status != 0L) {
    kind <- .Call(C_rm_kind_name, as.integer(res$status %% 256L))
    pos <- res$status %/% 256L
    field <- if (pos >= 1L && pos <= count) labels[[pos]] else res$field
    msg <- paste0(name, ": ", kind, if (nzchar(field)) paste0(" in ", field) else "",
                  if (nzchar(res$reason)) paste0(" (", res$reason, ")") else "")
    stop(structure(class = c("ricemath_error", "error", "condition"),
                   list(message = msg, call = sys.call(-1L), status = res$status, kind = kind,
                        field = field, reason = res$reason)))
  }
  outputs <- if (is.null(.rm_outputs[[name]])) "value" else .rm_outputs[[name]]
  results <- vector("list", length(outputs))
  names(results) <- outputs
  unavailable <- list()
  for (k in seq_along(outputs)) {
    note <- res$note[[k]]
    kind <- note %% 256L
    pos <- note %/% 256L
    subject <- if (pos >= 1L && pos <= count) labels[[pos]] else "an input"
    row <- res$gradient[((k - 1L) * count + 1L):(k * count)]
    if (kind == 1L) {
      text <- sprintf("%s: output %s: input %s is near a limit or seam", name, outputs[[k]], subject)
      warning(structure(class = c("near_limit", "warning", "condition"),
                        list(message = text, call = sys.call(-1L), input = subject,
                             output = outputs[[k]])))
    }
    if (kind == 2L || is.nan(res$value[[k]]) || anyNA(row)) {
      unavailable[[outputs[[k]]]] <- paste0(.Call(C_rm_note_text, as.integer(note)),
                                            " (input ", subject, ")")
      results[[k]] <- NA_real_
      next
    }
    acc <- res$value[[k]]
    for (i in seq_len(count)) {
      if (reads[[i]]$measured) {
        acc <- acc + row[[i]] * (values[[i]] - nominal(values[[i]]))
      }
    }
    results[[k]] <- acc
  }
  if (length(unavailable) == length(outputs)) {
    stop(structure(class = c("ricemath_unavailable", "ricemath_error", "error", "condition"),
                   list(message = paste0(name, ": no usable uncertainty: ",
                                         paste(names(unavailable), unlist(unavailable), collapse = "; ")),
                        call = sys.call(-1L), status = 102L, kind = "unavailable", field = "",
                        reason = "unavailable", unavailable = unavailable)))
  }
  if (length(outputs) == 1L) {
    return(results[[1L]])
  }
  structure(results, unavailable = unavailable, class = "uncertain_fields")
}

#' The fields of a result that have no usable uncertainty, with the reasons.
#' @export
unavailable <- function(x) attr(x, "unavailable")

#' @export
print.uncertain_fields <- function(x, ...) {
  for (name in names(x)) {
    cat(name, ": ", sep = "")
    if (name %in% names(unavailable(x))) {
      cat("NA (unavailable: ", unavailable(x)[[name]], ")\n", sep = "")
    } else {
      print(unclass(x)[[name]], ...)
    }
  }
  invisible(x)
}
