#!/usr/bin/env Rscript
# Each action's picture, from actions.tsv: a small screen, 24 by 16, and in it
# the parts the action puts windows in, filled, or a sign drawn in lines. In the
# hand of the studio's icons (crates/icons, draw/): round ends and joins, and
# the screen's corners turned as Kubai turns a window's, wider than a circle's.
# The lines are 1.5 where the set's are 1.75 on 24: these are drawn at a point a
# unit, the others at 14 or 15 points, and side by side they weigh the same. One
# color, which the window and the menu tint. Written to assets/icons/actions/;
# a picture of an action no longer in the table is deleted. And the pointer of the
# snap areas' pictures.
#
#   Rscript scripts/icons/actions.R
args <- commandArgs(FALSE)
here <- dirname(normalizePath(sub("^--file=", "", grep("^--file=", args, value = TRUE))))
out <- file.path(here, "../../crates/mado-app/assets/icons/actions")
table <- read.delim(file.path(here, "actions.tsv"), colClasses = "character", na.strings = NULL)

n <- function(x) format(round(x, 3), trim = TRUE, drop0trailing = TRUE, nsmall = 0)
# A box whose corners take `r` of its sides, by Kubai's own curve.
box <- function(x, y, w, h, r) {
  p <- function(...) paste(vapply(list(...), n, ""), collapse = " ")
  a <- r * 0.41
  b <- r * 0.163
  x2 <- x + w
  y2 <- y + h
  paste0(
    "M", p(x, y + r), "C", p(x, y + a, x, y + b * 2, x + b, y + b), "C", p(x + b * 2, y, x + a, y, x + r, y), "L", p(x2 - r, y),
    "C", p(x2 - a, y, x2 - b * 2, y, x2 - b, y + b), "C", p(x2, y + b * 2, x2, y + a, x2, y + r), "L", p(x2, y2 - r),
    "C", p(x2, y2 - a, x2, y2 - b * 2, x2 - b, y2 - b), "C", p(x2 - b * 2, y2, x2 - a, y2, x2 - r, y2), "L", p(x + r, y2),
    "C", p(x + a, y2, x + b * 2, y2, x + b, y2 - b), "C", p(x, y2 - b * 2, x, y2 - a, x, y2 - r), "Z"
  )
}
STROKE <- 1.5
line <- function(d) sprintf('<path d="%s" fill="none" stroke="currentColor" stroke-width="%s" stroke-linecap="round" stroke-linejoin="round"/>', d, STROKE)
solid <- function(d) sprintf('<path d="%s" fill="currentColor"/>', d)
screen <- line(box(1.75, 1.75, 20.5, 12.5, 4.2))
# The screen's inside, where a part is drawn, and the hair between two.
inside <- c(x = 3.4, y = 3.4, w = 17.2, h = 9.2)

draw <- function(parts, lines) {
  boxes <- strsplit(trimws(parts), " +")[[1]]
  boxes <- boxes[nzchar(boxes)]
  # Between two parts, a hair, a little more where each is a window. The
  # inside is one hair wider to the sums, so parts of one size are one size.
  gap <- if (length(boxes) > 1) 0.9 else 0.6
  span <- function(at, len, from, whole) c(from + at * (whole + gap), len * (whole + gap) - gap)
  filled <- vapply(boxes, function(b) {
    f <- vapply(strsplit(b, ",")[[1]], function(e) eval(parse(text = e)), 0)
    x <- span(f[1], f[3], inside[["x"]], inside[["w"]])
    y <- span(f[2], f[4], inside[["y"]], inside[["h"]])
    solid(box(x[1], y[1], x[2], y[2], min(2.2, x[2] / 2, y[2] / 2)))
  }, "")
  sign <- if (nzchar(lines)) line(lines)
  paste0('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16" width="24" height="16" fill="none">', screen, paste(filled, collapse = ""), sign, "</svg>\n")
}

dir.create(out, showWarnings = FALSE, recursive = TRUE)
unlink(setdiff(list.files(out, "[.]svg$", full.names = TRUE), file.path(out, paste0(table$action, ".svg"))))
for (i in seq_len(nrow(table))) cat(draw(table$parts[i], table$lines[i]), file = file.path(out, paste0(table$action[i], ".svg")))

# The Mac's pointer, for the snap areas' pictures: it is shown as the system
# draws it, black on a white halo, and not as the set's own outline of it.
pointer <- "M1.5 1.5L1.5 12.2L4.1 9.8L6 14L7.9 13.2L6.1 9.1L9.6 9.1Z"
for (p in list(c("mac-pointer", 0.7), c("mac-pointer-halo", 2.4))) {
  cat(sprintf('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 11 15" width="11" height="15"><path d="%s" fill="currentColor" stroke="currentColor" stroke-width="%s" stroke-linejoin="round"/></svg>\n', pointer, p[2]), file = file.path(out, "..", paste0(p[1], ".svg")))
}
cat(nrow(table), "pictures in", normalizePath(out), "\n")
