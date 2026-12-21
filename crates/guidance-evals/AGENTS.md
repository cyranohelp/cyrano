# Guidance model evals

- The evals send what the desktop app sends: they build every query with the
  desktop app's guidance model of the model's AI provider and the default
  instructions. Never copy its prompt, schema or parsing here.
- No screenshot shows anything personal: only the made-up user, the sample files
  of `capture/home/`, and public sites signed out. Never add a screenshot from a
  real computer.
- Every screenshot is made by its script in `screenshots/`, so that it can be
  made again: `mise run guidance-evals:capture <name>`. Never edit an image by
  hand.
- Take targets from the page's DOM or from AT-SPI. Measure one on the image only
  where those are wrong or absent, and say so in the script; recapturing moves
  nothing else, but check such targets on the new image.
- Build a case's turns after the first on the model's own answers. For a
  recovery, show a plausible near miss: a click on an element beside the target,
  close enough that the desktop app counts it as on the target. A click farther
  away ends the AI support session, with no turn after it.
- A target list holds every element that does what the request needs. When a
  miss turns out to be a valid path, add its element rather than keep a false
  failure. A case follows one route: the elements of other valid routes, whose
  screenshots it lacks, go in `other_route_targets`.
- A turn whose request asks for a value that the screen shows, such as a time,
  an amount or a date, lists it in `facts`, with every spelling that a right
  answer in the request's language may use. An explanation lists none.
- Every capture's clock shows the one moment that `capture/desktop.sh` sets. A
  page or a file that shows a date or a time agrees with it.
- Web pages beyond a few public ones are made up and served in the container,
  under a reserved `.example` name, so that no real site is copied.
- Cases come in every language the desktop app speaks, at least three in each.
- Every model that `mise run guidance-evals:benchmark` runs has its price in
  `ModelPrice::of_model`, read from its provider's own price page, with the date
  it was read: a model without one shows no cost on the site.
