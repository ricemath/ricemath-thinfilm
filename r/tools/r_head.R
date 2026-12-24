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
