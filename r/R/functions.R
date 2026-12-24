# Written by r/tools/gen_r.py from r/tools/r_head.R and capi/include/ricemath_thinfilm.h.

.polarization <- function(polarization) {
  if (is.character(polarization) && length(polarization) == 1L) {
    p <- tolower(polarization)
    if (p == "s") return(0L)
    if (p == "p") return(1L)
    stop("polarization must be \"s\", \"p\", 0 or 1", call. = FALSE)
  }
  polarization
}

.rm_result <- function(result) {
  if (result$status != 0L) {
    stop(structure(
      class = c("ricemath_thinfilm_error", "error", "condition"),
      list(
        message = if (nzchar(result$reason)) result$reason else "the call failed",
        call = sys.call(-1L),
        status = result$status,
        kind = result$status %% 256L,
        position = result$status %/% 256L,
        field = result$field
      )
    ))
  }
  result$value
}

#' The version of the C library
#' @return A string.
#' @export
thinfilm_version <- function() .Call(C_thinfilm_version)

#' The name of an error kind
#' @param code A status code.
#' @return A string.
#' @export
error_kind_name <- function(code) .Call(C_error_kind_name, code)


# Numbers with an uncertainty. This code runs only after the plain call found an argument that is
# not a number. The package knows only the class name `uncertain`, its accessors `nominal` and
# `std_dev`, the optional `covariance`, and the operators of the class.

.rm_unc <- function(x) inherits(x, "uncertain")

.rm_has_unc <- function(x) .rm_unc(x) || (is.list(x) && any(vapply(x, .rm_has_unc, NA)))

.rm_may <- function(x) is.object(x) || (is.list(x) && any(vapply(x, .rm_may, NA)))

.rm_type_error <- function(message) {
  stop(structure(class = c("ricemath_thinfilm_type_error", "error", "condition"),
                 list(message = message, call = NULL)))
}

.rm_acc <- function(name, x) {
  f <- get0(name, envir = globalenv(), mode = "function")
  if (is.null(f)) .rm_type_error(paste0("the class uncertain needs a function ", name))
  f(x)
}

.rm_real <- function(name, v) {
  if (.rm_unc(v)) {
    n <- as.numeric(.rm_acc("nominal", v))
    s <- as.numeric(.rm_acc("std_dev", v))
    if (length(n) != 1L || length(s) != 1L)
      .rm_type_error(paste0(name, " must be one uncertain number"))
    return(list(name = name, nominal = n, std_dev = s,
                source = if (is.na(s) || s != 0) v else NULL))
  }
  if (!is.numeric(v) || length(v) != 1L)
    .rm_type_error(paste0(name, " must be a number or an uncertain number"))
  list(name = name, nominal = as.numeric(v), std_dev = 0, source = NULL)
}

.rm_part <- function(v, key, position) {
  nm <- names(v)
  if (!is.null(nm) && key %in% nm) v[[key]] else v[[position]]
}

.rm_complex <- function(name, v) {
  if (.rm_unc(v)) return(list(.rm_real(name, v), .rm_real(name, 0)))
  if (is.list(v) && length(v) == 2L)
    return(list(.rm_real(name, .rm_part(v, "re", 1L)), .rm_real(name, .rm_part(v, "im", 2L))))
  if (!(is.numeric(v) || is.complex(v)) || length(v) != 1L)
    .rm_type_error(paste0(name, " must be a number or an uncertain number"))
  list(.rm_real(name, Re(v)), .rm_real(name, Im(v)))
}

.rm_flatten <- function(fname, kinds, params, args) {
  inputs <- list()
  for (i in seq_along(kinds)) {
    k <- kinds[[i]]
    if (k == "A") {
      if (.rm_has_unc(args[[i]]))
        .rm_type_error(paste0(fname, ": ", params[[i]],
                              " is an array input; it does not take an uncertain number"))
    } else if (k == "T") {
      inputs <- c(inputs, list(.rm_real(params[[i]], args[[i]])))
    } else if (k == "C") {
      inputs <- c(inputs, .rm_complex(params[[i]], args[[i]]))
    } else if (k == "L") {
      v <- args[[i]]
      if (!is.list(v) || length(v) != 2L)
        .rm_type_error(paste0(params[[i]], " must be a list of index and thickness"))
      inputs <- c(inputs, .rm_complex(params[[i]], .rm_part(v, "index", 1L)),
                  list(.rm_real(params[[i]], .rm_part(v, "thickness", 2L))))
    }
  }
  inputs
}

.rm_correlation <- function(inputs) {
  n <- length(inputs)
  m <- diag(1, n)
  used <- FALSE
  covariance <- get0("covariance", envir = globalenv(), mode = "function")
  for (i in seq_len(n)) for (j in seq_len(i - 1L)) {
    a <- inputs[[i]]
    b <- inputs[[j]]
    if (is.null(a$source) || is.null(b$source)) next
    if (identical(a$source, b$source)) {
      r <- 1
    } else if (is.function(covariance) && is.finite(a$std_dev) && is.finite(b$std_dev)) {
      r <- max(-1, min(1, as.numeric(covariance(a$source, b$source)) / (a$std_dev * b$std_dev)))
    } else next
    if (is.finite(r) && r != 0) {
      m[i, j] <- m[j, i] <- r
      used <- TRUE
    }
  }
  if (used) as.numeric(t(m)) else NULL
}

.rm_build <- function(value, std, g, inputs, correlation) {
  n <- length(inputs)
  keep <- which(vapply(inputs, function(x) !is.null(x$source), NA) & (is.na(g) | g != 0))
  if (!length(keep)) return(value)
  variance <- 0
  for (i in keep) for (j in keep) {
    r <- if (i == j) 1 else if (is.null(correlation)) 0 else correlation[(i - 1L) * n + j]
    variance <- variance + g[i] * g[j] * inputs[[i]]$std_dev * inputs[[j]]$std_dev * r
  }
  own <- sqrt(max(variance, 0))
  scale <- if (own > 0 && is.finite(std)) std / own else 1
  if (abs(scale - 1) <= 1e-12) scale <- 1
  result <- value
  for (i in keep) result <- result + (g[i] * scale) * (inputs[[i]]$source - inputs[[i]]$nominal)
  result
}

.rm_fields <- list(
  T = "value", C = c("re", "im"), ellipsometric_angles = c("psi", "delta"),
  tir_phase_shifts = c("s", "p"), v_coat_thicknesses = c("outer", "inner")
)

.rm_object <- function(fname, plain, prop, kinds, params, args, out_kind) {
  tried <- tryCatch(list(plain()), error = function(e) e)
  if (!inherits(tried, "error")) return(tried[[1L]])
  if (!any(vapply(args, .rm_has_unc, NA))) stop(tried)
  kinds <- strsplit(kinds, " ", fixed = TRUE)[[1L]]
  if (is.null(prop)) {
    for (i in seq_along(args)) if (.rm_has_unc(args[[i]]))
      .rm_type_error(paste0(fname, ": ", params[[i]],
                            " is an array input; it does not take an uncertain number"))
  }
  lead <- kinds %in% c("P", "U", "R")
  inputs <- .rm_flatten(fname, kinds[!lead], params[!lead], args[!lead])
  correlation <- .rm_correlation(inputs)
  nominal <- vapply(inputs, function(x) x$nominal, 0)
  std_dev <- vapply(inputs, function(x) x$std_dev, 0)
  res <- do.call(.Call, c(list(prop), args[lead], list(nominal, std_dev, correlation)))
  res <- .rm_result(res)
  n <- length(inputs)
  m <- length(res[[1L]])
  fnames <- .rm_fields[[fname]]
  if (is.null(fnames)) fnames <- .rm_fields[[out_kind]]
  if (is.null(fnames) || length(fnames) != m) fnames <- paste0("out", seq_len(m) - 1L)
  fields <- vector("list", m)
  reasons <- list()
  warned <- character()
  for (k in seq_len(m)) {
    note <- res[[3L]][k]
    kind <- bitwAnd(note, 255L)
    position <- bitwShiftR(note, 8L)
    origin <- if (position >= 1L && position <= n) inputs[[position]]$name else ""
    if (kind == 2L) {
      text <- .Call(C_uncertain_note_text, note)
      reasons[[fnames[[k]]]] <- if (nzchar(origin)) paste0(text, " (input ", origin, ")") else text
      fields[[k]] <- NA_real_
      next
    }
    if (kind == 1L && !(origin %in% warned)) {
      warned <- c(warned, origin)
      warning(structure(class = c("ricemath_thinfilm_near_limit", "warning", "condition"),
        list(message = paste0(fname, ": input ", origin, " is within 2 std_dev of a limit or seam"),
             call = NULL, input = origin)))
    }
    row <- res[[4L]][((k - 1L) * n + 1L):(k * n)]
    fields[[k]] <- .rm_build(res[[1L]][k], res[[2L]][k], row, inputs, correlation)
  }
  if (m == 1L) return(fields[[1L]])
  names(fields) <- fnames
  structure(c(fields, list(unavailable = reasons)), class = "ricemath_uncertain_result")
}

#' @export
print.ricemath_uncertain_result <- function(x, ...) {
  reasons <- x[["unavailable"]]
  for (n in setdiff(names(x), "unavailable")) {
    if (n %in% names(reasons)) {
      cat(n, ": NA (unavailable: ", reasons[[n]], ")\n", sep = "")
    } else {
      cat(n, ":\n", sep = "")
      print(x[[n]], ...)
    }
  }
  invisible(x)
}
normal_index <- function(index, tangential_index) {
  if (.rm_may(index) || .rm_may(tangential_index))
    return(.rm_object("normal_index", function() .rm_result(.Call(C_normal_index, index, tangential_index)), C_normal_index_propagate,
      "C T", c("index", "tangential_index"),
      list(index, tangential_index), "C"))
  .rm_result(.Call(C_normal_index, index, tangential_index))
}

normal_index_f32 <- function(index, tangential_index) {
  if (.rm_may(index) || .rm_may(tangential_index))
    return(.rm_object("normal_index", function() .rm_result(.Call(C_normal_index_f32, index, tangential_index)), C_normal_index_f32_propagate,
      "C T", c("index", "tangential_index"),
      list(index, tangential_index), "C"))
  .rm_result(.Call(C_normal_index_f32, index, tangential_index))
}

fresnel_reflection <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("fresnel_reflection", function() .rm_result(.Call(C_fresnel_reflection, .polarization(polarization), incident, transmitted, tangential_index)), C_fresnel_reflection_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "C"))
  .rm_result(.Call(C_fresnel_reflection, .polarization(polarization), incident, transmitted, tangential_index))
}

fresnel_reflection_f32 <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("fresnel_reflection", function() .rm_result(.Call(C_fresnel_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index)), C_fresnel_reflection_f32_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "C"))
  .rm_result(.Call(C_fresnel_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

fresnel_transmission <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("fresnel_transmission", function() .rm_result(.Call(C_fresnel_transmission, .polarization(polarization), incident, transmitted, tangential_index)), C_fresnel_transmission_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "C"))
  .rm_result(.Call(C_fresnel_transmission, .polarization(polarization), incident, transmitted, tangential_index))
}

fresnel_transmission_f32 <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("fresnel_transmission", function() .rm_result(.Call(C_fresnel_transmission_f32, .polarization(polarization), incident, transmitted, tangential_index)), C_fresnel_transmission_f32_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "C"))
  .rm_result(.Call(C_fresnel_transmission_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_reflectance <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("interface_reflectance", function() .rm_result(.Call(C_interface_reflectance, .polarization(polarization), incident, transmitted, tangential_index)), C_interface_reflectance_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "T"))
  .rm_result(.Call(C_interface_reflectance, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_reflectance_f32 <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("interface_reflectance", function() .rm_result(.Call(C_interface_reflectance_f32, .polarization(polarization), incident, transmitted, tangential_index)), C_interface_reflectance_f32_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "T"))
  .rm_result(.Call(C_interface_reflectance_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_transmittance <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("interface_transmittance", function() .rm_result(.Call(C_interface_transmittance, .polarization(polarization), incident, transmitted, tangential_index)), C_interface_transmittance_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "T"))
  .rm_result(.Call(C_interface_transmittance, .polarization(polarization), incident, transmitted, tangential_index))
}

interface_transmittance_f32 <- function(polarization, incident, transmitted, tangential_index) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index))
    return(.rm_object("interface_transmittance", function() .rm_result(.Call(C_interface_transmittance_f32, .polarization(polarization), incident, transmitted, tangential_index)), C_interface_transmittance_f32_propagate,
      "P C C T", c("polarization", "incident", "transmitted", "tangential_index"),
      list(.polarization(polarization), incident, transmitted, tangential_index), "T"))
  .rm_result(.Call(C_interface_transmittance_f32, .polarization(polarization), incident, transmitted, tangential_index))
}

brewster_angle <- function(incident, transmitted) {
  if (.rm_may(incident) || .rm_may(transmitted))
    return(.rm_object("brewster_angle", function() .rm_result(.Call(C_brewster_angle, incident, transmitted)), C_brewster_angle_propagate,
      "T T", c("incident", "transmitted"),
      list(incident, transmitted), "T"))
  .rm_result(.Call(C_brewster_angle, incident, transmitted))
}

brewster_angle_f32 <- function(incident, transmitted) {
  if (.rm_may(incident) || .rm_may(transmitted))
    return(.rm_object("brewster_angle", function() .rm_result(.Call(C_brewster_angle_f32, incident, transmitted)), C_brewster_angle_f32_propagate,
      "T T", c("incident", "transmitted"),
      list(incident, transmitted), "T"))
  .rm_result(.Call(C_brewster_angle_f32, incident, transmitted))
}

critical_angle <- function(incident, transmitted) {
  if (.rm_may(incident) || .rm_may(transmitted))
    return(.rm_object("critical_angle", function() .rm_result(.Call(C_critical_angle, incident, transmitted)), C_critical_angle_propagate,
      "T T", c("incident", "transmitted"),
      list(incident, transmitted), "T"))
  .rm_result(.Call(C_critical_angle, incident, transmitted))
}

critical_angle_f32 <- function(incident, transmitted) {
  if (.rm_may(incident) || .rm_may(transmitted))
    return(.rm_object("critical_angle", function() .rm_result(.Call(C_critical_angle_f32, incident, transmitted)), C_critical_angle_f32_propagate,
      "T T", c("incident", "transmitted"),
      list(incident, transmitted), "T"))
  .rm_result(.Call(C_critical_angle_f32, incident, transmitted))
}

refraction_angle <- function(incident, transmitted, angle) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle))
    return(.rm_object("refraction_angle", function() .rm_result(.Call(C_refraction_angle, incident, transmitted, angle)), C_refraction_angle_propagate,
      "T T T", c("incident", "transmitted", "angle"),
      list(incident, transmitted, angle), "T"))
  .rm_result(.Call(C_refraction_angle, incident, transmitted, angle))
}

refraction_angle_f32 <- function(incident, transmitted, angle) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle))
    return(.rm_object("refraction_angle", function() .rm_result(.Call(C_refraction_angle_f32, incident, transmitted, angle)), C_refraction_angle_f32_propagate,
      "T T T", c("incident", "transmitted", "angle"),
      list(incident, transmitted, angle), "T"))
  .rm_result(.Call(C_refraction_angle_f32, incident, transmitted, angle))
}

film_reflection <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_reflection", function() .rm_result(.Call(C_film_reflection, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_reflection_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_film_reflection, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_reflection_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_reflection", function() .rm_result(.Call(C_film_reflection_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_reflection_f32_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_film_reflection_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmission <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_transmission", function() .rm_result(.Call(C_film_transmission, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_transmission_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_film_transmission, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmission_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_transmission", function() .rm_result(.Call(C_film_transmission_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_transmission_f32_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_film_transmission_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_reflectance <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_reflectance", function() .rm_result(.Call(C_film_reflectance, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_reflectance_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_film_reflectance, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_reflectance_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_reflectance", function() .rm_result(.Call(C_film_reflectance_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_reflectance_f32_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_film_reflectance_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmittance <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_transmittance", function() .rm_result(.Call(C_film_transmittance, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_transmittance_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_film_transmittance, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

film_transmittance_f32 <- function(polarization, ambient, film, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_transmittance", function() .rm_result(.Call(C_film_transmittance_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle)), C_film_transmittance_f32_propagate,
      "P T L C T T", c("polarization", "ambient", "film", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, film, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_film_transmittance_f32, .polarization(polarization), ambient, film, substrate, wavelength, angle))
}

internal_transmittance <- function(layer, tangential_index, wavelength) {
  if (.rm_may(layer) || .rm_may(tangential_index) || .rm_may(wavelength))
    return(.rm_object("internal_transmittance", function() .rm_result(.Call(C_internal_transmittance, layer, tangential_index, wavelength)), C_internal_transmittance_propagate,
      "L T T", c("layer", "tangential_index", "wavelength"),
      list(layer, tangential_index, wavelength), "T"))
  .rm_result(.Call(C_internal_transmittance, layer, tangential_index, wavelength))
}

internal_transmittance_f32 <- function(layer, tangential_index, wavelength) {
  if (.rm_may(layer) || .rm_may(tangential_index) || .rm_may(wavelength))
    return(.rm_object("internal_transmittance", function() .rm_result(.Call(C_internal_transmittance_f32, layer, tangential_index, wavelength)), C_internal_transmittance_f32_propagate,
      "L T T", c("layer", "tangential_index", "wavelength"),
      list(layer, tangential_index, wavelength), "T"))
  .rm_result(.Call(C_internal_transmittance_f32, layer, tangential_index, wavelength))
}

cascade_reflectance <- function(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal) {
  if (.rm_may(front_reflectance) || .rm_may(front_transmittance) || .rm_may(front_reflectance_back) || .rm_may(front_transmittance_back) || .rm_may(back_reflectance) || .rm_may(internal))
    return(.rm_object("cascade_reflectance", function() .rm_result(.Call(C_cascade_reflectance, front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal)), C_cascade_reflectance_propagate,
      "T T T T T T", c("front_reflectance", "front_transmittance", "front_reflectance_back", "front_transmittance_back", "back_reflectance", "internal"),
      list(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal), "T"))
  .rm_result(.Call(C_cascade_reflectance, front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal))
}

cascade_reflectance_f32 <- function(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal) {
  if (.rm_may(front_reflectance) || .rm_may(front_transmittance) || .rm_may(front_reflectance_back) || .rm_may(front_transmittance_back) || .rm_may(back_reflectance) || .rm_may(internal))
    return(.rm_object("cascade_reflectance", function() .rm_result(.Call(C_cascade_reflectance_f32, front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal)), C_cascade_reflectance_f32_propagate,
      "T T T T T T", c("front_reflectance", "front_transmittance", "front_reflectance_back", "front_transmittance_back", "back_reflectance", "internal"),
      list(front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal), "T"))
  .rm_result(.Call(C_cascade_reflectance_f32, front_reflectance, front_transmittance, front_reflectance_back, front_transmittance_back, back_reflectance, internal))
}

cascade_transmittance <- function(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal) {
  if (.rm_may(front_transmittance) || .rm_may(front_reflectance_back) || .rm_may(back_reflectance) || .rm_may(back_transmittance) || .rm_may(internal))
    return(.rm_object("cascade_transmittance", function() .rm_result(.Call(C_cascade_transmittance, front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal)), C_cascade_transmittance_propagate,
      "T T T T T", c("front_transmittance", "front_reflectance_back", "back_reflectance", "back_transmittance", "internal"),
      list(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal), "T"))
  .rm_result(.Call(C_cascade_transmittance, front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal))
}

cascade_transmittance_f32 <- function(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal) {
  if (.rm_may(front_transmittance) || .rm_may(front_reflectance_back) || .rm_may(back_reflectance) || .rm_may(back_transmittance) || .rm_may(internal))
    return(.rm_object("cascade_transmittance", function() .rm_result(.Call(C_cascade_transmittance_f32, front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal)), C_cascade_transmittance_f32_propagate,
      "T T T T T", c("front_transmittance", "front_reflectance_back", "back_reflectance", "back_transmittance", "internal"),
      list(front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal), "T"))
  .rm_result(.Call(C_cascade_transmittance_f32, front_transmittance, front_reflectance_back, back_reflectance, back_transmittance, internal))
}

slab_reflectance <- function(polarization, ambient, slab, exit, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(slab) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("slab_reflectance", function() .rm_result(.Call(C_slab_reflectance, .polarization(polarization), ambient, slab, exit, wavelength, angle)), C_slab_reflectance_propagate,
      "P T L T T T", c("polarization", "ambient", "slab", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, slab, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_slab_reflectance, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

slab_reflectance_f32 <- function(polarization, ambient, slab, exit, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(slab) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("slab_reflectance", function() .rm_result(.Call(C_slab_reflectance_f32, .polarization(polarization), ambient, slab, exit, wavelength, angle)), C_slab_reflectance_f32_propagate,
      "P T L T T T", c("polarization", "ambient", "slab", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, slab, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_slab_reflectance_f32, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

slab_transmittance <- function(polarization, ambient, slab, exit, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(slab) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("slab_transmittance", function() .rm_result(.Call(C_slab_transmittance, .polarization(polarization), ambient, slab, exit, wavelength, angle)), C_slab_transmittance_propagate,
      "P T L T T T", c("polarization", "ambient", "slab", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, slab, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_slab_transmittance, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

slab_transmittance_f32 <- function(polarization, ambient, slab, exit, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(slab) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("slab_transmittance", function() .rm_result(.Call(C_slab_transmittance_f32, .polarization(polarization), ambient, slab, exit, wavelength, angle)), C_slab_transmittance_f32_propagate,
      "P T L T T T", c("polarization", "ambient", "slab", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, slab, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_slab_transmittance_f32, .polarization(polarization), ambient, slab, exit, wavelength, angle))
}

pseudo_dielectric <- function(r_p, r_s, ambient, angle) {
  if (.rm_may(r_p) || .rm_may(r_s) || .rm_may(ambient) || .rm_may(angle))
    return(.rm_object("pseudo_dielectric", function() .rm_result(.Call(C_pseudo_dielectric, r_p, r_s, ambient, angle)), C_pseudo_dielectric_propagate,
      "C C T T", c("r_p", "r_s", "ambient", "angle"),
      list(r_p, r_s, ambient, angle), "C"))
  .rm_result(.Call(C_pseudo_dielectric, r_p, r_s, ambient, angle))
}

pseudo_dielectric_f32 <- function(r_p, r_s, ambient, angle) {
  if (.rm_may(r_p) || .rm_may(r_s) || .rm_may(ambient) || .rm_may(angle))
    return(.rm_object("pseudo_dielectric", function() .rm_result(.Call(C_pseudo_dielectric_f32, r_p, r_s, ambient, angle)), C_pseudo_dielectric_f32_propagate,
      "C C T T", c("r_p", "r_s", "ambient", "angle"),
      list(r_p, r_s, ambient, angle), "C"))
  .rm_result(.Call(C_pseudo_dielectric_f32, r_p, r_s, ambient, angle))
}

quarter_wave_thickness <- function(index, wavelength, tangential_index) {
  if (.rm_may(index) || .rm_may(wavelength) || .rm_may(tangential_index))
    return(.rm_object("quarter_wave_thickness", function() .rm_result(.Call(C_quarter_wave_thickness, index, wavelength, tangential_index)), C_quarter_wave_thickness_propagate,
      "T T T", c("index", "wavelength", "tangential_index"),
      list(index, wavelength, tangential_index), "T"))
  .rm_result(.Call(C_quarter_wave_thickness, index, wavelength, tangential_index))
}

quarter_wave_thickness_f32 <- function(index, wavelength, tangential_index) {
  if (.rm_may(index) || .rm_may(wavelength) || .rm_may(tangential_index))
    return(.rm_object("quarter_wave_thickness", function() .rm_result(.Call(C_quarter_wave_thickness_f32, index, wavelength, tangential_index)), C_quarter_wave_thickness_f32_propagate,
      "T T T", c("index", "wavelength", "tangential_index"),
      list(index, wavelength, tangential_index), "T"))
  .rm_result(.Call(C_quarter_wave_thickness_f32, index, wavelength, tangential_index))
}

bragg_reflectance <- function(high, low, pairs, ambient, substrate) {
  if (.rm_may(high) || .rm_may(low) || .rm_may(ambient) || .rm_may(substrate))
    return(.rm_object("bragg_reflectance", function() .rm_result(.Call(C_bragg_reflectance, high, low, pairs, ambient, substrate)), C_bragg_reflectance_propagate,
      "T T U T T", c("high", "low", "pairs", "ambient", "substrate"),
      list(high, low, pairs, ambient, substrate), "T"))
  .rm_result(.Call(C_bragg_reflectance, high, low, pairs, ambient, substrate))
}

bragg_reflectance_f32 <- function(high, low, pairs, ambient, substrate) {
  if (.rm_may(high) || .rm_may(low) || .rm_may(ambient) || .rm_may(substrate))
    return(.rm_object("bragg_reflectance", function() .rm_result(.Call(C_bragg_reflectance_f32, high, low, pairs, ambient, substrate)), C_bragg_reflectance_f32_propagate,
      "T T U T T", c("high", "low", "pairs", "ambient", "substrate"),
      list(high, low, pairs, ambient, substrate), "T"))
  .rm_result(.Call(C_bragg_reflectance_f32, high, low, pairs, ambient, substrate))
}

bragg_bandwidth <- function(high, low) {
  if (.rm_may(high) || .rm_may(low))
    return(.rm_object("bragg_bandwidth", function() .rm_result(.Call(C_bragg_bandwidth, high, low)), C_bragg_bandwidth_propagate,
      "T T", c("high", "low"),
      list(high, low), "T"))
  .rm_result(.Call(C_bragg_bandwidth, high, low))
}

bragg_bandwidth_f32 <- function(high, low) {
  if (.rm_may(high) || .rm_may(low))
    return(.rm_object("bragg_bandwidth", function() .rm_result(.Call(C_bragg_bandwidth_f32, high, low)), C_bragg_bandwidth_f32_propagate,
      "T T", c("high", "low"),
      list(high, low), "T"))
  .rm_result(.Call(C_bragg_bandwidth_f32, high, low))
}

ellipsometric_angles <- function(r_p, r_s) {
  if (.rm_may(r_p) || .rm_may(r_s))
    return(.rm_object("ellipsometric_angles", function() .rm_result(.Call(C_ellipsometric_angles, r_p, r_s)), C_ellipsometric_angles_propagate,
      "C C", c("r_p", "r_s"),
      list(r_p, r_s), "2"))
  .rm_result(.Call(C_ellipsometric_angles, r_p, r_s))
}

ellipsometric_angles_f32 <- function(r_p, r_s) {
  if (.rm_may(r_p) || .rm_may(r_s))
    return(.rm_object("ellipsometric_angles", function() .rm_result(.Call(C_ellipsometric_angles_f32, r_p, r_s)), C_ellipsometric_angles_f32_propagate,
      "C C", c("r_p", "r_s"),
      list(r_p, r_s), "2"))
  .rm_result(.Call(C_ellipsometric_angles_f32, r_p, r_s))
}

chromaticity <- function(xyz) {
  if (.rm_may(xyz))
    return(.rm_object("chromaticity", function() .rm_result(.Call(C_chromaticity, xyz)), NULL,
      "A", c("xyz"),
      list(xyz), "2"))
  .rm_result(.Call(C_chromaticity, xyz))
}

chromaticity_f32 <- function(xyz) {
  if (.rm_may(xyz))
    return(.rm_object("chromaticity", function() .rm_result(.Call(C_chromaticity_f32, xyz)), NULL,
      "A", c("xyz"),
      list(xyz), "2"))
  .rm_result(.Call(C_chromaticity_f32, xyz))
}

cielab <- function(xyz, white) {
  if (.rm_may(xyz) || .rm_may(white))
    return(.rm_object("cielab", function() .rm_result(.Call(C_cielab, xyz, white)), NULL,
      "A A", c("xyz", "white"),
      list(xyz, white), "3"))
  .rm_result(.Call(C_cielab, xyz, white))
}

cielab_f32 <- function(xyz, white) {
  if (.rm_may(xyz) || .rm_may(white))
    return(.rm_object("cielab", function() .rm_result(.Call(C_cielab_f32, xyz, white)), NULL,
      "A A", c("xyz", "white"),
      list(xyz, white), "3"))
  .rm_result(.Call(C_cielab_f32, xyz, white))
}

stack_reflection <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_reflection", function() .rm_result(.Call(C_stack_reflection, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_stack_reflection, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_reflection_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_reflection", function() .rm_result(.Call(C_stack_reflection_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_stack_reflection_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmission <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_transmission", function() .rm_result(.Call(C_stack_transmission, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_stack_transmission, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmission_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_transmission", function() .rm_result(.Call(C_stack_transmission_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "C"))
  .rm_result(.Call(C_stack_transmission_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_reflectance <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_reflectance", function() .rm_result(.Call(C_stack_reflectance, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_reflectance, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_reflectance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_reflectance", function() .rm_result(.Call(C_stack_reflectance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_reflectance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmittance <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_transmittance", function() .rm_result(.Call(C_stack_transmittance, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_transmittance, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_transmittance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_transmittance", function() .rm_result(.Call(C_stack_transmittance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_transmittance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_absorptance <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_absorptance", function() .rm_result(.Call(C_stack_absorptance, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_absorptance, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_absorptance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_absorptance", function() .rm_result(.Call(C_stack_absorptance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_absorptance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

tristimulus <- function(spectrum, x_weights, y_weights, z_weights) {
  if (.rm_may(spectrum) || .rm_may(x_weights) || .rm_may(y_weights) || .rm_may(z_weights))
    return(.rm_object("tristimulus", function() .rm_result(.Call(C_tristimulus, spectrum, x_weights, y_weights, z_weights)), NULL,
      "A A A A", c("spectrum", "x_weights", "y_weights", "z_weights"),
      list(spectrum, x_weights, y_weights, z_weights), "T"))
  .rm_result(.Call(C_tristimulus, spectrum, x_weights, y_weights, z_weights))
}

tristimulus_f32 <- function(spectrum, x_weights, y_weights, z_weights) {
  if (.rm_may(spectrum) || .rm_may(x_weights) || .rm_may(y_weights) || .rm_may(z_weights))
    return(.rm_object("tristimulus", function() .rm_result(.Call(C_tristimulus_f32, spectrum, x_weights, y_weights, z_weights)), NULL,
      "A A A A", c("spectrum", "x_weights", "y_weights", "z_weights"),
      list(spectrum, x_weights, y_weights, z_weights), "T"))
  .rm_result(.Call(C_tristimulus_f32, spectrum, x_weights, y_weights, z_weights))
}

ideal_ar_index <- function(ambient, substrate) {
  if (.rm_may(ambient) || .rm_may(substrate))
    return(.rm_object("ideal_ar_index", function() .rm_result(.Call(C_ideal_ar_index, ambient, substrate)), C_ideal_ar_index_propagate,
      "T T", c("ambient", "substrate"),
      list(ambient, substrate), "T"))
  .rm_result(.Call(C_ideal_ar_index, ambient, substrate))
}

ideal_ar_index_f32 <- function(ambient, substrate) {
  if (.rm_may(ambient) || .rm_may(substrate))
    return(.rm_object("ideal_ar_index", function() .rm_result(.Call(C_ideal_ar_index_f32, ambient, substrate)), C_ideal_ar_index_f32_propagate,
      "T T", c("ambient", "substrate"),
      list(ambient, substrate), "T"))
  .rm_result(.Call(C_ideal_ar_index_f32, ambient, substrate))
}

quarter_wave_ar_reflectance <- function(ambient, film, substrate) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate))
    return(.rm_object("quarter_wave_ar_reflectance", function() .rm_result(.Call(C_quarter_wave_ar_reflectance, ambient, film, substrate)), C_quarter_wave_ar_reflectance_propagate,
      "T T T", c("ambient", "film", "substrate"),
      list(ambient, film, substrate), "T"))
  .rm_result(.Call(C_quarter_wave_ar_reflectance, ambient, film, substrate))
}

quarter_wave_ar_reflectance_f32 <- function(ambient, film, substrate) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(substrate))
    return(.rm_object("quarter_wave_ar_reflectance", function() .rm_result(.Call(C_quarter_wave_ar_reflectance_f32, ambient, film, substrate)), C_quarter_wave_ar_reflectance_f32_propagate,
      "T T T", c("ambient", "film", "substrate"),
      list(ambient, film, substrate), "T"))
  .rm_result(.Call(C_quarter_wave_ar_reflectance_f32, ambient, film, substrate))
}

v_coat_thicknesses <- function(ambient, outer, inner, substrate, wavelength) {
  if (.rm_may(ambient) || .rm_may(outer) || .rm_may(inner) || .rm_may(substrate) || .rm_may(wavelength))
    return(.rm_object("v_coat_thicknesses", function() .rm_result(.Call(C_v_coat_thicknesses, ambient, outer, inner, substrate, wavelength)), C_v_coat_thicknesses_propagate,
      "T T T T T", c("ambient", "outer", "inner", "substrate", "wavelength"),
      list(ambient, outer, inner, substrate, wavelength), "2"))
  .rm_result(.Call(C_v_coat_thicknesses, ambient, outer, inner, substrate, wavelength))
}

v_coat_thicknesses_f32 <- function(ambient, outer, inner, substrate, wavelength) {
  if (.rm_may(ambient) || .rm_may(outer) || .rm_may(inner) || .rm_may(substrate) || .rm_may(wavelength))
    return(.rm_object("v_coat_thicknesses", function() .rm_result(.Call(C_v_coat_thicknesses_f32, ambient, outer, inner, substrate, wavelength)), C_v_coat_thicknesses_f32_propagate,
      "T T T T T", c("ambient", "outer", "inner", "substrate", "wavelength"),
      list(ambient, outer, inner, substrate, wavelength), "2"))
  .rm_result(.Call(C_v_coat_thicknesses_f32, ambient, outer, inner, substrate, wavelength))
}

rho_from_angles <- function(psi, delta) {
  if (.rm_may(psi) || .rm_may(delta))
    return(.rm_object("rho_from_angles", function() .rm_result(.Call(C_rho_from_angles, psi, delta)), C_rho_from_angles_propagate,
      "T T", c("psi", "delta"),
      list(psi, delta), "C"))
  .rm_result(.Call(C_rho_from_angles, psi, delta))
}

rho_from_angles_f32 <- function(psi, delta) {
  if (.rm_may(psi) || .rm_may(delta))
    return(.rm_object("rho_from_angles", function() .rm_result(.Call(C_rho_from_angles_f32, psi, delta)), C_rho_from_angles_f32_propagate,
      "T T", c("psi", "delta"),
      list(psi, delta), "C"))
  .rm_result(.Call(C_rho_from_angles_f32, psi, delta))
}

ellipsometric_nsc <- function(psi, delta) {
  if (.rm_may(psi) || .rm_may(delta))
    return(.rm_object("ellipsometric_nsc", function() .rm_result(.Call(C_ellipsometric_nsc, psi, delta)), C_ellipsometric_nsc_propagate,
      "T T", c("psi", "delta"),
      list(psi, delta), "3"))
  .rm_result(.Call(C_ellipsometric_nsc, psi, delta))
}

ellipsometric_nsc_f32 <- function(psi, delta) {
  if (.rm_may(psi) || .rm_may(delta))
    return(.rm_object("ellipsometric_nsc", function() .rm_result(.Call(C_ellipsometric_nsc_f32, psi, delta)), C_ellipsometric_nsc_f32_propagate,
      "T T", c("psi", "delta"),
      list(psi, delta), "3"))
  .rm_result(.Call(C_ellipsometric_nsc_f32, psi, delta))
}

pseudo_dielectric_from_angles <- function(psi, delta, ambient, angle) {
  if (.rm_may(psi) || .rm_may(delta) || .rm_may(ambient) || .rm_may(angle))
    return(.rm_object("pseudo_dielectric_from_angles", function() .rm_result(.Call(C_pseudo_dielectric_from_angles, psi, delta, ambient, angle)), C_pseudo_dielectric_from_angles_propagate,
      "T T T T", c("psi", "delta", "ambient", "angle"),
      list(psi, delta, ambient, angle), "C"))
  .rm_result(.Call(C_pseudo_dielectric_from_angles, psi, delta, ambient, angle))
}

pseudo_dielectric_from_angles_f32 <- function(psi, delta, ambient, angle) {
  if (.rm_may(psi) || .rm_may(delta) || .rm_may(ambient) || .rm_may(angle))
    return(.rm_object("pseudo_dielectric_from_angles", function() .rm_result(.Call(C_pseudo_dielectric_from_angles_f32, psi, delta, ambient, angle)), C_pseudo_dielectric_from_angles_f32_propagate,
      "T T T T", c("psi", "delta", "ambient", "angle"),
      list(psi, delta, ambient, angle), "C"))
  .rm_result(.Call(C_pseudo_dielectric_from_angles_f32, psi, delta, ambient, angle))
}

incoherent_stack_reflectance <- function(polarization, ambient, layers, exit, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("incoherent_stack_reflectance", function() .rm_result(.Call(C_incoherent_stack_reflectance, .polarization(polarization), ambient, layers, exit, wavelength, angle)), NULL,
      "A T A T T T", c("polarization", "ambient", "layers", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_incoherent_stack_reflectance, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_reflectance_f32 <- function(polarization, ambient, layers, exit, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("incoherent_stack_reflectance", function() .rm_result(.Call(C_incoherent_stack_reflectance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle)), NULL,
      "A T A T T T", c("polarization", "ambient", "layers", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_incoherent_stack_reflectance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_transmittance <- function(polarization, ambient, layers, exit, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("incoherent_stack_transmittance", function() .rm_result(.Call(C_incoherent_stack_transmittance, .polarization(polarization), ambient, layers, exit, wavelength, angle)), NULL,
      "A T A T T T", c("polarization", "ambient", "layers", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_incoherent_stack_transmittance, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_transmittance_f32 <- function(polarization, ambient, layers, exit, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("incoherent_stack_transmittance", function() .rm_result(.Call(C_incoherent_stack_transmittance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle)), NULL,
      "A T A T T T", c("polarization", "ambient", "layers", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_incoherent_stack_transmittance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_absorptance <- function(polarization, ambient, layers, exit, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("incoherent_stack_absorptance", function() .rm_result(.Call(C_incoherent_stack_absorptance, .polarization(polarization), ambient, layers, exit, wavelength, angle)), NULL,
      "A T A T T T", c("polarization", "ambient", "layers", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_incoherent_stack_absorptance, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

incoherent_stack_absorptance_f32 <- function(polarization, ambient, layers, exit, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(exit) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("incoherent_stack_absorptance", function() .rm_result(.Call(C_incoherent_stack_absorptance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle)), NULL,
      "A T A T T T", c("polarization", "ambient", "layers", "exit", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, exit, wavelength, angle), "T"))
  .rm_result(.Call(C_incoherent_stack_absorptance_f32, .polarization(polarization), ambient, layers, exit, wavelength, angle))
}

stack_layer_absorptance <- function(polarization, ambient, layers, substrate, wavelength, angle, layer) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle) || .rm_may(layer))
    return(.rm_object("stack_layer_absorptance", function() .rm_result(.Call(C_stack_layer_absorptance, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer)), NULL,
      "A T A C T T A", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle", "layer"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle, layer), "T"))
  .rm_result(.Call(C_stack_layer_absorptance, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer))
}

stack_layer_absorptance_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle, layer) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle) || .rm_may(layer))
    return(.rm_object("stack_layer_absorptance", function() .rm_result(.Call(C_stack_layer_absorptance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer)), NULL,
      "A T A C T T A", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle", "layer"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle, layer), "T"))
  .rm_result(.Call(C_stack_layer_absorptance_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer))
}

stack_flux_at <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle) || .rm_may(layer) || .rm_may(depth))
    return(.rm_object("stack_flux_at", function() .rm_result(.Call(C_stack_flux_at, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth)), NULL,
      "A T A C T T A T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle", "layer", "depth"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth), "T"))
  .rm_result(.Call(C_stack_flux_at, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_flux_at_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle) || .rm_may(layer) || .rm_may(depth))
    return(.rm_object("stack_flux_at", function() .rm_result(.Call(C_stack_flux_at_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth)), NULL,
      "A T A C T T A T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle", "layer", "depth"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth), "T"))
  .rm_result(.Call(C_stack_flux_at_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_absorption_density <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle) || .rm_may(layer) || .rm_may(depth))
    return(.rm_object("stack_absorption_density", function() .rm_result(.Call(C_stack_absorption_density, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth)), NULL,
      "A T A C T T A T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle", "layer", "depth"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth), "T"))
  .rm_result(.Call(C_stack_absorption_density, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_absorption_density_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle, layer, depth) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle) || .rm_may(layer) || .rm_may(depth))
    return(.rm_object("stack_absorption_density", function() .rm_result(.Call(C_stack_absorption_density_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth)), NULL,
      "A T A C T T A T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle", "layer", "depth"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth), "T"))
  .rm_result(.Call(C_stack_absorption_density_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle, layer, depth))
}

stack_layer_absorptances <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_layer_absorptances", function() .rm_result(.Call(C_stack_layer_absorptances, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_layer_absorptances, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_layer_absorptances_f32 <- function(polarization, ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(polarization) || .rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_layer_absorptances", function() .rm_result(.Call(C_stack_layer_absorptances_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle)), NULL,
      "A T A C T T", c("polarization", "ambient", "layers", "substrate", "wavelength", "angle"),
      list(.polarization(polarization), ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_layer_absorptances_f32, .polarization(polarization), ambient, layers, substrate, wavelength, angle))
}

stack_ellipsometric_angles <- function(ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_ellipsometric_angles", function() .rm_result(.Call(C_stack_ellipsometric_angles, ambient, layers, substrate, wavelength, angle)), NULL,
      "T A C T T", c("ambient", "layers", "substrate", "wavelength", "angle"),
      list(ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_ellipsometric_angles, ambient, layers, substrate, wavelength, angle))
}

stack_ellipsometric_angles_f32 <- function(ambient, layers, substrate, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(layers) || .rm_may(substrate) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("stack_ellipsometric_angles", function() .rm_result(.Call(C_stack_ellipsometric_angles_f32, ambient, layers, substrate, wavelength, angle)), NULL,
      "T A C T T", c("ambient", "layers", "substrate", "wavelength", "angle"),
      list(ambient, layers, substrate, wavelength, angle), "T"))
  .rm_result(.Call(C_stack_ellipsometric_angles_f32, ambient, layers, substrate, wavelength, angle))
}

tir_phase_shifts <- function(incident, transmitted, angle) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle))
    return(.rm_object("tir_phase_shifts", function() .rm_result(.Call(C_tir_phase_shifts, incident, transmitted, angle)), C_tir_phase_shifts_propagate,
      "T T T", c("incident", "transmitted", "angle"),
      list(incident, transmitted, angle), "2"))
  .rm_result(.Call(C_tir_phase_shifts, incident, transmitted, angle))
}

tir_phase_shifts_f32 <- function(incident, transmitted, angle) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle))
    return(.rm_object("tir_phase_shifts", function() .rm_result(.Call(C_tir_phase_shifts_f32, incident, transmitted, angle)), C_tir_phase_shifts_f32_propagate,
      "T T T", c("incident", "transmitted", "angle"),
      list(incident, transmitted, angle), "2"))
  .rm_result(.Call(C_tir_phase_shifts_f32, incident, transmitted, angle))
}

tir_phase_difference <- function(incident, transmitted, angle) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle))
    return(.rm_object("tir_phase_difference", function() .rm_result(.Call(C_tir_phase_difference, incident, transmitted, angle)), C_tir_phase_difference_propagate,
      "T T T", c("incident", "transmitted", "angle"),
      list(incident, transmitted, angle), "T"))
  .rm_result(.Call(C_tir_phase_difference, incident, transmitted, angle))
}

tir_phase_difference_f32 <- function(incident, transmitted, angle) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle))
    return(.rm_object("tir_phase_difference", function() .rm_result(.Call(C_tir_phase_difference_f32, incident, transmitted, angle)), C_tir_phase_difference_f32_propagate,
      "T T T", c("incident", "transmitted", "angle"),
      list(incident, transmitted, angle), "T"))
  .rm_result(.Call(C_tir_phase_difference_f32, incident, transmitted, angle))
}

penetration_depth <- function(incident, transmitted, angle, wavelength) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle) || .rm_may(wavelength))
    return(.rm_object("penetration_depth", function() .rm_result(.Call(C_penetration_depth, incident, transmitted, angle, wavelength)), C_penetration_depth_propagate,
      "T T T T", c("incident", "transmitted", "angle", "wavelength"),
      list(incident, transmitted, angle, wavelength), "T"))
  .rm_result(.Call(C_penetration_depth, incident, transmitted, angle, wavelength))
}

penetration_depth_f32 <- function(incident, transmitted, angle, wavelength) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(angle) || .rm_may(wavelength))
    return(.rm_object("penetration_depth", function() .rm_result(.Call(C_penetration_depth_f32, incident, transmitted, angle, wavelength)), C_penetration_depth_f32_propagate,
      "T T T T", c("incident", "transmitted", "angle", "wavelength"),
      list(incident, transmitted, angle, wavelength), "T"))
  .rm_result(.Call(C_penetration_depth_f32, incident, transmitted, angle, wavelength))
}

xyz_from_cielab <- function(lab, white) {
  if (.rm_may(lab) || .rm_may(white))
    return(.rm_object("xyz_from_cielab", function() .rm_result(.Call(C_xyz_from_cielab, lab, white)), NULL,
      "A A", c("lab", "white"),
      list(lab, white), "3"))
  .rm_result(.Call(C_xyz_from_cielab, lab, white))
}

xyz_from_cielab_f32 <- function(lab, white) {
  if (.rm_may(lab) || .rm_may(white))
    return(.rm_object("xyz_from_cielab", function() .rm_result(.Call(C_xyz_from_cielab_f32, lab, white)), NULL,
      "A A", c("lab", "white"),
      list(lab, white), "3"))
  .rm_result(.Call(C_xyz_from_cielab_f32, lab, white))
}

cielch <- function(lab) {
  if (.rm_may(lab))
    return(.rm_object("cielch", function() .rm_result(.Call(C_cielch, lab)), NULL,
      "A", c("lab"),
      list(lab), "3"))
  .rm_result(.Call(C_cielch, lab))
}

cielch_f32 <- function(lab) {
  if (.rm_may(lab))
    return(.rm_object("cielch", function() .rm_result(.Call(C_cielch_f32, lab)), NULL,
      "A", c("lab"),
      list(lab), "3"))
  .rm_result(.Call(C_cielch_f32, lab))
}

delta_e76 <- function(lab1, lab2) {
  if (.rm_may(lab1) || .rm_may(lab2))
    return(.rm_object("delta_e76", function() .rm_result(.Call(C_delta_e76, lab1, lab2)), NULL,
      "A A", c("lab1", "lab2"),
      list(lab1, lab2), "T"))
  .rm_result(.Call(C_delta_e76, lab1, lab2))
}

delta_e76_f32 <- function(lab1, lab2) {
  if (.rm_may(lab1) || .rm_may(lab2))
    return(.rm_object("delta_e76", function() .rm_result(.Call(C_delta_e76_f32, lab1, lab2)), NULL,
      "A A", c("lab1", "lab2"),
      list(lab1, lab2), "T"))
  .rm_result(.Call(C_delta_e76_f32, lab1, lab2))
}

delta_e2000 <- function(lab1, lab2) {
  if (.rm_may(lab1) || .rm_may(lab2))
    return(.rm_object("delta_e2000", function() .rm_result(.Call(C_delta_e2000, lab1, lab2)), NULL,
      "A A", c("lab1", "lab2"),
      list(lab1, lab2), "T"))
  .rm_result(.Call(C_delta_e2000, lab1, lab2))
}

delta_e2000_f32 <- function(lab1, lab2) {
  if (.rm_may(lab1) || .rm_may(lab2))
    return(.rm_object("delta_e2000", function() .rm_result(.Call(C_delta_e2000_f32, lab1, lab2)), NULL,
      "A A", c("lab1", "lab2"),
      list(lab1, lab2), "T"))
  .rm_result(.Call(C_delta_e2000_f32, lab1, lab2))
}

rough_reflection <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("rough_reflection", function() .rm_result(.Call(C_rough_reflection, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_rough_reflection_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "C"))
  .rm_result(.Call(C_rough_reflection, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_reflection_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("rough_reflection", function() .rm_result(.Call(C_rough_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_rough_reflection_f32_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "C"))
  .rm_result(.Call(C_rough_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

debye_waller_reflection <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("debye_waller_reflection", function() .rm_result(.Call(C_debye_waller_reflection, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_debye_waller_reflection_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "C"))
  .rm_result(.Call(C_debye_waller_reflection, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

debye_waller_reflection_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("debye_waller_reflection", function() .rm_result(.Call(C_debye_waller_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_debye_waller_reflection_f32_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "C"))
  .rm_result(.Call(C_debye_waller_reflection_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_transmission <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("rough_transmission", function() .rm_result(.Call(C_rough_transmission, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_rough_transmission_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "C"))
  .rm_result(.Call(C_rough_transmission, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_transmission_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("rough_transmission", function() .rm_result(.Call(C_rough_transmission_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_rough_transmission_f32_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "C"))
  .rm_result(.Call(C_rough_transmission_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_interface_reflectance <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("rough_interface_reflectance", function() .rm_result(.Call(C_rough_interface_reflectance, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_rough_interface_reflectance_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "T"))
  .rm_result(.Call(C_rough_interface_reflectance, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

rough_interface_reflectance_f32 <- function(polarization, incident, transmitted, tangential_index, wavelength, roughness) {
  if (.rm_may(incident) || .rm_may(transmitted) || .rm_may(tangential_index) || .rm_may(wavelength) || .rm_may(roughness))
    return(.rm_object("rough_interface_reflectance", function() .rm_result(.Call(C_rough_interface_reflectance_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness)), C_rough_interface_reflectance_f32_propagate,
      "P C C T T T", c("polarization", "incident", "transmitted", "tangential_index", "wavelength", "roughness"),
      list(.polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness), "T"))
  .rm_result(.Call(C_rough_interface_reflectance_f32, .polarization(polarization), incident, transmitted, tangential_index, wavelength, roughness))
}

film_phase_thickness <- function(ambient, film, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_phase_thickness", function() .rm_result(.Call(C_film_phase_thickness, ambient, film, wavelength, angle)), C_film_phase_thickness_propagate,
      "T L T T", c("ambient", "film", "wavelength", "angle"),
      list(ambient, film, wavelength, angle), "C"))
  .rm_result(.Call(C_film_phase_thickness, ambient, film, wavelength, angle))
}

film_phase_thickness_f32 <- function(ambient, film, wavelength, angle) {
  if (.rm_may(ambient) || .rm_may(film) || .rm_may(wavelength) || .rm_may(angle))
    return(.rm_object("film_phase_thickness", function() .rm_result(.Call(C_film_phase_thickness_f32, ambient, film, wavelength, angle)), C_film_phase_thickness_f32_propagate,
      "T L T T", c("ambient", "film", "wavelength", "angle"),
      list(ambient, film, wavelength, angle), "C"))
  .rm_result(.Call(C_film_phase_thickness_f32, ambient, film, wavelength, angle))
}

film_extremum_wavelength <- function(ambient, film_index, thickness, angle, order) {
  if (.rm_may(ambient) || .rm_may(film_index) || .rm_may(thickness) || .rm_may(angle) || .rm_may(order))
    return(.rm_object("film_extremum_wavelength", function() .rm_result(.Call(C_film_extremum_wavelength, ambient, film_index, thickness, angle, order)), C_film_extremum_wavelength_propagate,
      "T T T T R", c("ambient", "film_index", "thickness", "angle", "order"),
      list(ambient, film_index, thickness, angle, order), "T"))
  .rm_result(.Call(C_film_extremum_wavelength, ambient, film_index, thickness, angle, order))
}

film_extremum_wavelength_f32 <- function(ambient, film_index, thickness, angle, order) {
  if (.rm_may(ambient) || .rm_may(film_index) || .rm_may(thickness) || .rm_may(angle) || .rm_may(order))
    return(.rm_object("film_extremum_wavelength", function() .rm_result(.Call(C_film_extremum_wavelength_f32, ambient, film_index, thickness, angle, order)), C_film_extremum_wavelength_f32_propagate,
      "T T T T R", c("ambient", "film_index", "thickness", "angle", "order"),
      list(ambient, film_index, thickness, angle, order), "T"))
  .rm_result(.Call(C_film_extremum_wavelength_f32, ambient, film_index, thickness, angle, order))
}

film_thickness_from_fringes <- function(ambient, film_index, angle, wavelength_1, wavelength_2) {
  if (.rm_may(ambient) || .rm_may(film_index) || .rm_may(angle) || .rm_may(wavelength_1) || .rm_may(wavelength_2))
    return(.rm_object("film_thickness_from_fringes", function() .rm_result(.Call(C_film_thickness_from_fringes, ambient, film_index, angle, wavelength_1, wavelength_2)), C_film_thickness_from_fringes_propagate,
      "T T T T T", c("ambient", "film_index", "angle", "wavelength_1", "wavelength_2"),
      list(ambient, film_index, angle, wavelength_1, wavelength_2), "T"))
  .rm_result(.Call(C_film_thickness_from_fringes, ambient, film_index, angle, wavelength_1, wavelength_2))
}

film_thickness_from_fringes_f32 <- function(ambient, film_index, angle, wavelength_1, wavelength_2) {
  if (.rm_may(ambient) || .rm_may(film_index) || .rm_may(angle) || .rm_may(wavelength_1) || .rm_may(wavelength_2))
    return(.rm_object("film_thickness_from_fringes", function() .rm_result(.Call(C_film_thickness_from_fringes_f32, ambient, film_index, angle, wavelength_1, wavelength_2)), C_film_thickness_from_fringes_f32_propagate,
      "T T T T T", c("ambient", "film_index", "angle", "wavelength_1", "wavelength_2"),
      list(ambient, film_index, angle, wavelength_1, wavelength_2), "T"))
  .rm_result(.Call(C_film_thickness_from_fringes_f32, ambient, film_index, angle, wavelength_1, wavelength_2))
}
