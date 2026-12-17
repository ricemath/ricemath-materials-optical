# Given the result rows of the repository fixtures (made by the Rust core), when each f64 row
# is run through the package, then the status, the field and the result bits agree.
# The gate sets RICEMATH_MATERIALS_OPTICAL_RESULTS to the results file.

hex_to_double <- function(words) {
  vapply(words, function(h) {
    bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(rev(bytes), "double", endian = "little")
  }, numeric(1), USE.NAMES = FALSE)
}

double_to_hex <- function(values) {
  vapply(values, function(v) {
    paste(rev(as.character(writeBin(v, raw(), endian = "little"))), collapse = "")
  }, character(1), USE.NAMES = FALSE)
}

path <- Sys.getenv("RICEMATH_MATERIALS_OPTICAL_RESULTS", unset = "")

test_that("the results file is named", {
  skip_if(!nzchar(path) && !nzchar(Sys.getenv("NOT_CRAN")) && FALSE)
  expect_true(nzchar(path), info = "set RICEMATH_MATERIALS_OPTICAL_RESULTS")
})

test_that("every f64 fixture row agrees with the C library", {
  skip_if_not(nzchar(path))
  lines <- readLines(path)
  end <- grep("^END ", lines)
  expect_length(end, 1L)
  rows <- strsplit(lines[seq_len(end - 1L)], "\t", fixed = TRUE)
  expect_equal(length(rows), as.integer(sub("^END ", "", lines[end])))
  names <- rm_function_names()
  expect_length(names, 46L)
  differences <- character()
  seen <- integer()
  for (r in rows) {
    expect_length(r, 8L)
    if (r[2L] != "f64") next
    fn <- as.integer(r[3L]) + 1L
    seen <- c(seen, fn)
    input <- if (r[5L] == "-") numeric() else hex_to_double(strsplit(r[5L], ",", fixed = TRUE)[[1L]])
    res <- ricemathmaterialsoptical:::.rm_raw(names[fn], input)
    want_status <- as.integer(r[7L])
    want_field <- if (r[8L] == "-") "" else r[8L]
    got <- if (length(res$values)) paste(double_to_hex(res$values), collapse = ",") else "-"
    if (res$status != want_status || res$field != want_field || got != r[6L]) {
      differences <- c(differences, sprintf("%s case %s: %d/%d %s/%s", names[fn], r[4L],
                                            res$status, want_status, res$field, want_field))
    }
  }
  expect_equal(head(differences, 10L), character())
  expect_equal(sort(unique(seen)), 1:46)
})
