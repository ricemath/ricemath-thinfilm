# Given numbers with an uncertainty (a small S3 test class with the accessors and operators that
# the package expects), when the normal functions run, then the results agree with
# tests/data/uncertain_reference.tsv. Offline. Scenarios: tests/features/uncertain_r_*.feature.

.reg <- new.env()
.reg$sd <- numeric(0)
.reg$next_id <- 0L

# Linear test class: nominal and derivatives with respect to named independent sources.
.mk <- function(n, d) structure(list(n = n, d = d), class = "uncertain")
U <- function(n, s) {
  .reg$next_id <- .reg$next_id + 1L
  id <- paste0("s", .reg$next_id)
  .reg$sd[id] <- s
  .mk(n, setNames(1, id))
}
.num <- function(x) if (inherits(x, "uncertain")) x$n else x
.der <- function(x) if (inherits(x, "uncertain")) x$d else numeric(0)
.comb <- function(a, b, ka, kb) {
  ids <- union(names(a), names(b))
  out <- setNames(numeric(length(ids)), ids)
  out[names(a)] <- out[names(a)] + ka * a
  out[names(b)] <- out[names(b)] + kb * b
  out
}
Ops.uncertain <- function(e1, e2) {
  if (.Generic == "+") return(.mk(.num(e1) + .num(e2), .comb(.der(e1), .der(e2), 1, 1)))
  if (.Generic == "-") {
    if (missing(e2)) return(.mk(-.num(e1), -.der(e1)))
    return(.mk(.num(e1) - .num(e2), .comb(.der(e1), .der(e2), 1, -1)))
  }
  if (.Generic == "*") {
    if (inherits(e1, "uncertain") && inherits(e2, "uncertain")) stop("test class: no product")
    return(.mk(.num(e1) * .num(e2), .num(e1) * .der(e2) + .num(e2) * .der(e1)))
  }
  stop("test class: operator not supported")
}
registerS3method("Ops", "uncertain", Ops.uncertain)
nominal <- function(x) x$n
std_dev <- function(x) sqrt(sum(x$d^2 * .reg$sd[names(x$d)]^2))
covariance <- function(x, y) {
  ids <- intersect(names(x$d), names(y$d))
  sum(x$d[ids] * y$d[ids] * .reg$sd[ids]^2)
}
# The package finds the accessors from the global environment, as for a class of another package.
for (f in c("nominal", "std_dev", "covariance")) assign(f, get(f), envir = globalenv())
withr::defer(rm(list = c("nominal", "std_dev", "covariance"), envir = globalenv()),
             teardown_env())

root <- normalizePath(file.path("..", "..", ".."))
ref_path <- file.path(root, "tests", "data", "uncertain_reference.tsv")
if (!file.exists(ref_path)) ref_path <- Sys.getenv("RICEMATH_UNCERTAIN_REFERENCE", ref_path)
ref <- read.table(ref_path, sep = "\t", comment.char = "#", stringsAsFactors = FALSE,
                  col.names = c("fn", "comp", "pol", "values", "std", "rho", "grad", "out"))
nums <- function(s) as.numeric(strsplit(s, ";", fixed = TRUE)[[1L]])
ns <- asNamespace("ricemaththinfilm")
SKIP <- c("bragg_reflectance", "film_extremum_wavelength")

# Arguments in the order of the plain function; kinds come from the generated source.
args_for <- function(fn, pol, vals, std, uncertain) {
  kinds <- strsplit(.kinds[[fn]], " ")[[1L]]
  i <- 0L
  num <- function() {
    i <<- i + 1L
    if (uncertain) U(vals[i], std[i]) else vals[i]
  }
  out <- list()
  for (k in kinds) {
    out[[length(out) + 1L]] <- switch(k,
      P = pol,
      T = num(),
      C = if (uncertain) list(re = num(), im = num()) else complex(real = vals[i + 1L], imaginary = vals[(i <<- i + 2L)]),
      L = {
        z <- if (uncertain) list(re = num(), im = num()) else complex(real = vals[i + 1L], imaginary = vals[(i <<- i + 2L)])
        list(index = z, thickness = num())
      },
      stop("kind not supported: ", k))
  }
  out
}

# Kinds of the plain functions: the guard text of each generated function names them.
.kinds <- local({
  src <- readLines(file.path(root, "r", "R", "functions.R"))
  idx <- grep('^      "[PTCLRUA ]+", c\\(', src)
  nm <- sub('^    return\\(.rm_object\\("([a-z_0-9]+)".*$', "\\1", src[idx - 1L])
  setNames(sub('^      "([PTCLRUA ]+)".*$', "\\1", src[idx]), nm)
})

ok_fn <- function(fn) fn %in% names(.kinds) && !(fn %in% SKIP)

test_that("plain call unchanged", {
  desc <- readLines(file.path(root, "r", "DESCRIPTION"))
  expect_false(any(grepl("^Imports:", desc)))
  expect_identical(brewster_angle(1.0, 1.5), atan(1.5 / 1.0))
  expect_type(film_reflection("s", 1.0, list(index = 1.5, thickness = 100), 1.5, 550, 0), "complex")
  expect_error(brewster_angle("a", 1.5), "one number")
  expect_error(brewster_angle(1, 2, 3))
  e <- tryCatch(critical_angle(1.0, 1.5), error = function(e) e)
  expect_s3_class(e, "ricemath_thinfilm_error")
  expect_false("package:uncertainties" %in% search())
})

test_that("value and std_dev match the reference", {
  seen <- 0L
  for (r in seq_len(nrow(ref))) {
    row <- ref[r, ]
    if (!ok_fn(row$fn) || row$rho != 0) next
    vals <- nums(row$values)
    std <- nums(row$std)
    pol <- if (row$pol == "S") 0L else 1L
    f <- get(row$fn, envir = ns)
    plain <- do.call(f, args_for(row$fn, pol, vals, std, FALSE))
    got <- suppressWarnings(do.call(f, args_for(row$fn, pol, vals, std, TRUE)))
    pick <- function(v) {
      if (inherits(v, "uncertain")) return(v)
      if (is.list(v)) return(v[[row$comp + 1L]])
      v
    }
    plain_n <- if (is.complex(plain)) c(Re(plain), Im(plain))[row$comp + 1L] else plain[row$comp + 1L]
    g <- pick(got)
    expect_identical(writeBin(nominal(g), raw()), writeBin(as.numeric(plain_n), raw()), info = row$fn)
    expect_equal(std_dev(g), row$out, tolerance = 1e-9, info = row$fn)
    seen <- seen + 1L
  }
  expect_gt(seen, 40L)
})

test_that("x minus x", {
  x <- U(1.0, 0.001)
  a <- brewster_angle(x, 1.5)
  b <- brewster_angle(x, 1.6)
  expected <- abs(-1.5 / (1 + 1.5^2) + 1.6 / (1 + 1.6^2)) * 0.001
  expect_equal(std_dev(a - b), expected, tolerance = 1e-6)
  expect_lt(std_dev(a - b), sqrt(std_dev(a)^2 + std_dev(b)^2))
  expect_equal(std_dev(a - a), 0)
  both <- brewster_angle(x, x + 0.5)
  expect_true(std_dev(both) >= 0 && std_dev(both) < 1e-3)
})

test_that("near limit warns, outside errors", {
  w <- NULL
  r <- withCallingHandlers(critical_angle(U(1.5, 0.001), U(1.0, 0.3)),
    ricemath_thinfilm_near_limit = function(cond) {
      w <<- cond
      invokeRestart("muffleWarning")
    })
  expect_false(is.null(w))
  expect_true(w$input %in% c("incident", "transmitted"))
  expect_match(conditionMessage(w), w$input)
  expect_true(std_dev(r) > 0)
  expect_error(critical_angle(U(1.0, 0.001), U(1.5, 0.001)), class = "ricemath_thinfilm_error")
})

test_that("corner and jump", {
  w <- 0L
  r <- withCallingHandlers(bragg_bandwidth(U(2.3, 0.01), U(2.3, 0.01)),
    ricemath_thinfilm_near_limit = function(cond) {
      w <<- w + 1L
      invokeRestart("muffleWarning")
    })
  expect_gt(w, 0L)
  expect_true(is.finite(std_dev(r)))
  j <- suppressWarnings(ellipsometric_angles(
    list(re = U(-1.0, 0.001), im = U(0.0, 0.001)), list(re = U(1.0, 0.001), im = U(0.0, 0.001))))
  expect_true(is.na(j$delta))
  expect_true("delta" %in% names(j$unavailable))
  expect_true(std_dev(j$psi) > 0)
  expect_output(print(j), "unavailable")
})

test_that("bad std_dev and batch input", {
  bad <- function(s) .mk(1.0, setNames(1, "bad")) -> x
  for (s in c(-0.1, Inf, NaN)) {
    .reg$sd["bad"] <- s
    expect_error(brewster_angle(.mk(1.0, c(bad = 1)), 1.5), "std_dev")
  }
  expect_error(stack_reflectance(0L, 1.0, list(list(index = U(1.5, 0.01), thickness = 100)),
                                 1.5, 550, 0), "array input", class = "ricemath_thinfilm_type_error")
  expect_error(tristimulus(c(1, 2), c(1, 2), c(1, 2), list(U(1, 0.1), 2)), "array input",
               class = "ricemath_thinfilm_type_error")
})
