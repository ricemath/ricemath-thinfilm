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

