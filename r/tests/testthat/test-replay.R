# Given the result stream of the Rust library for every fixture, when each line is replayed
# through the R package, then the bits, the status and the error field agree.
# The stream comes from the gate in RICEMATH_THINFILM_RESULTS.

# Function ID order of the stream. I integer, C complex, L layer, V triple, T number,
# M layer list, A spectrum.
layouts <- c(
  normal_index = "CT", fresnel_reflection = "ICCT", fresnel_transmission = "ICCT",
  interface_reflectance = "ICCT", interface_transmittance = "ICCT",
  brewster_angle = "TT", critical_angle = "TT", refraction_angle = "TTT",
  film_reflection = "ITLCTT", film_transmission = "ITLCTT",
  film_reflectance = "ITLCTT", film_transmittance = "ITLCTT",
  internal_transmittance = "LTT", cascade_reflectance = "TTTTTT",
  cascade_transmittance = "TTTTT", slab_reflectance = "ITLTTT",
  slab_transmittance = "ITLTTT", pseudo_dielectric = "CCTT",
  quarter_wave_thickness = "TTT", bragg_reflectance = "TTITT", bragg_bandwidth = "TT",
  ellipsometric_angles = "CC", chromaticity = "V", cielab = "VV",
  stack_reflection = "ITMCTT", stack_transmission = "ITMCTT",
  stack_reflectance = "ITMCTT", stack_transmittance = "ITMCTT",
  stack_absorptance = "ITMCTT", tristimulus = "AAAA", tir_phase_shifts = "TTT",
  tir_phase_difference = "TTT", penetration_depth = "TTTT", xyz_from_cielab = "VV",
  cielch = "V", delta_e76 = "VV", delta_e2000 = "VV",
  stack_ellipsometric_angles = "TMCTT", rho_from_angles = "TT", ellipsometric_nsc = "TT",
  pseudo_dielectric_from_angles = "TTTT", film_phase_thickness = "TLTT",
  film_extremum_wavelength = "TTTTT", film_thickness_from_fringes = "TTTTT",
  incoherent_stack_reflectance = "ITMTTT", incoherent_stack_transmittance = "ITMTTT",
  incoherent_stack_absorptance = "ITMTTT", ideal_ar_index = "TT",
  quarter_wave_ar_reflectance = "TTT", v_coat_thicknesses = "TTTTT",
  stack_layer_absorptance = "ITMCTTI", stack_layer_absorptances = "ITMCTT",
  stack_flux_at = "ITMCTTIT", stack_absorption_density = "ITMCTTIT",
  rough_reflection = "ICCTTT", debye_waller_reflection = "ICCTTT",
  rough_transmission = "ICCTTT", rough_interface_reflectance = "ICCTTT"
)

from_bits <- function(word) {
  stopifnot(grepl("^[0-9a-f]{16}$", word))
  pairs <- substring(word, seq(1L, 15L, 2L), seq(2L, 16L, 2L))
  readBin(as.raw(strtoi(pairs, 16L)), "double", endian = "big")
}

to_bits <- function(x) paste(as.character(writeBin(x, raw(), endian = "big")), collapse = "")

wire_numbers <- function(text) {
  if (text == "-") return(numeric(0))
  vapply(strsplit(text, ";", fixed = TRUE)[[1]], from_bits, numeric(1), USE.NAMES = FALSE)
}

take <- function(env, count) {
  stopifnot(count >= 0, count <= length(env$wire))
  head <- env$wire[seq_len(count)]
  env$wire <- env$wire[seq_len(length(env$wire) - count) + count]
  head
}

take_layer <- function(env) {
  v <- take(env, 3L)
  list(index = complex(real = v[1], imaginary = v[2]), thickness = v[3])
}

wire_arguments <- function(layout, text) {
  env <- new.env()
  env$wire <- wire_numbers(text)
  args <- list()
  spectra <- 0L
  for (kind in strsplit(layout, "")[[1]]) {
    args[[length(args) + 1L]] <- switch(kind,
      M = {
        n <- take(env, 1L)
        lapply(seq_len(n), function(i) take_layer(env))
      },
      A = {
        spectra <- spectra + 1L
        n <- if (spectra < 4L) take(env, 1L) else length(env$wire)
        take(env, n)
      },
      I = take(env, 1L),
      L = take_layer(env),
      C = {
        v <- take(env, 2L)
        complex(real = v[1], imaginary = v[2])
      },
      V = take(env, 3L),
      take(env, 1L)
    )
  }
  stopifnot(length(env$wire) == 0L)
  args
}

# The C status counts the length argument after each layer list.
c_status <- function(name, status) {
  position <- status %/% 256L
  kind <- status %% 256L
  if (position > 6L && name %in% c("stack_layer_absorptance", "stack_flux_at",
                                   "stack_absorption_density")) return(kind)
  prefix <- substr(layouts[[name]], 1L, if (position > 0L) position - 1L else 0L)
  lengths <- lengths(regmatches(prefix, gregexpr("M", prefix)))
  kind + 256L * (position + lengths)
}

flatten <- function(value) {
  if (is.complex(value)) c(Re(value), Im(value)) else as.numeric(value)
}

replay_one <- function(row) {
  fun <- get(if (row$precision == "f32") paste0(row$name, "_f32") else row$name,
             envir = asNamespace("ricemaththinfilm"))
  status <- 0L
  field <- "-"
  encoded <- "-"
  outcome <- tryCatch(do.call(fun, row$args), ricemath_thinfilm_error = function(e) e)
  if (inherits(outcome, "ricemath_thinfilm_error")) {
    status <- outcome$status
    field <- if (nzchar(outcome$field)) outcome$field else "-"
  } else {
    encoded <- paste(vapply(flatten(outcome), to_bits, ""), collapse = ";")
  }
  expected <- c_status(row$name, row$status)
  if (status == expected && field == row$field && encoded == row$expected) return(NULL)
  sprintf("%s %s %s: expected %d/%s/%s, got %d/%s/%s", row$precision, row$name, row$label,
          expected, row$expected, row$field, status, encoded, field)
}

load_rows <- function(path) {
  lines <- readLines(path)
  end <- NA_integer_
  rows <- list()
  for (line in lines) {
    stopifnot(is.na(end))
    if (grepl("^END [0-9]+$", line)) {
      end <- as.integer(sub("^END ", "", line))
      next
    }
    cols <- strsplit(line, "\t", fixed = TRUE)[[1]]
    stopifnot(length(cols) == 8L, cols[1] == "R", cols[2] %in% c("f64", "f32"))
    id <- as.integer(cols[3])
    name <- names(layouts)[id + 1L]
    rows[[length(rows) + 1L]] <- list(
      precision = cols[2], name = name, label = cols[4],
      args = wire_arguments(layouts[[name]], cols[5]), expected = cols[6],
      status = as.integer(cols[7]), field = cols[8]
    )
  }
  stopifnot(!is.na(end))
  list(rows = rows, end = end)
}

test_that("Given the Rust result stream, when each line is replayed, then all agree", {
  path <- Sys.getenv("RICEMATH_THINFILM_RESULTS")
  if (!nzchar(path)) skip("RICEMATH_THINFILM_RESULTS names the fixture result stream")
  loaded <- load_rows(path)
  expect_equal(length(loaded$rows), loaded$end)
  differences <- Filter(Negate(is.null), lapply(loaded$rows, replay_one))
  expect_equal(length(differences), 0L, info = paste(head(unlist(differences), 10L), collapse = "\n"))
  for (precision in c("f64", "f32")) {
    seen <- unique(vapply(Filter(function(r) r$precision == precision, loaded$rows),
                          function(r) r$name, ""))
    expect_equal(sort(setdiff(names(layouts), seen)), character(0))
  }
})

test_that("Given the exports, when counted, then every function of the header has a name", {
  listed <- readLines(test_path("names.txt"))
  expected <- c(names(layouts), paste0(names(layouts), "_f32"))
  expect_equal(sort(listed), sort(expected))
  expect_true(all(listed %in% getNamespaceExports("ricemaththinfilm")))
})
