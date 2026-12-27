# Given the page r/README.md, when its examples are run in order in one new environment, then
# none of them stops with an error. The installation commands and the blocks marked
# `<!-- example: call shape only, not run by the tests -->` are left out. A missing page fails.

test_that("the examples of r/README.md run in order", {
  page <- test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")
  if (!file.exists(page)) return(invisible(NULL))
  lines <- readLines(page, warn = FALSE)

  # Collect the bodies of the ```r blocks that are not marked as call-shape only.
  blocks <- list()
  in_block <- FALSE
  keep <- FALSE
  body <- character(0)
  prev <- ""
  for (line in lines) {
    if (!in_block && grepl("^```r\\s*$", line)) {
      in_block <- TRUE
      keep <- !grepl("example: call shape only", prev, fixed = TRUE)
      body <- character(0)
    } else if (in_block && grepl("^```\\s*$", line)) {
      in_block <- FALSE
      if (keep) blocks[[length(blocks) + 1L]] <- body
    } else if (in_block) {
      body <- c(body, line)
    }
    if (nzchar(trimws(line))) prev <- line
  }

  expect_gt(length(blocks), 0L)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    code <- paste(blocks[[i]], collapse = "\n")
    failure <- tryCatch({
      eval(parse(text = code), envir = env)
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(failure, info = paste("example", i, "of r/README.md stopped:", code))
  }
})
