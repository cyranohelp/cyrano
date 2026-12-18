// The site's viewer requests, as CloudFront Functions (JavaScript runtime 2.0)
// run them, before the cache: one function per behavior and event, so it does
// all three.
//
// - `www.` redirects to the apex, keeping the path and the query string.
// - `/downloads/<file>` is `<file>` in the downloads bucket, at its root.
// - Pages are folders: `/it/` and `/it` are `/it/index.html`.

function queryStringOf(querystring) {
  var parts = [];
  for (var name in querystring) {
    var parameter = querystring[name];
    var values = parameter.multiValue ? parameter.multiValue : [parameter];
    for (var index = 0; index < values.length; index++) {
      parts.push(
        values[index].value === "" ? name : name + "=" + values[index].value,
      );
    }
  }
  return parts.length > 0 ? "?" + parts.join("&") : "";
}

// oxlint-disable-next-line no-unused-vars -- CloudFront calls it by its name.
function handler(event) {
  var request = event.request;
  var host = request.headers.host ? request.headers.host.value : "";
  if (host.indexOf("www.") === 0) {
    return {
      statusCode: 301,
      statusDescription: "Moved Permanently",
      headers: {
        location: {
          value:
            "https://" +
            host.slice("www.".length) +
            request.uri +
            queryStringOf(request.querystring),
        },
      },
    };
  }
  if (request.uri.indexOf("/downloads/") === 0) {
    request.uri = request.uri.slice("/downloads".length);
    return request;
  }
  var lastSegment = request.uri.slice(request.uri.lastIndexOf("/") + 1);
  if (lastSegment === "") {
    request.uri += "index.html";
  } else if (lastSegment.indexOf(".") === -1) {
    request.uri += "/index.html";
  }
  return request;
}
