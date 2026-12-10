# gallery-refresh

## Context

Refreshing the private gallery could reuse images from the previous review.

## Decisions

- Keep the gallery URL stable. Version the report and screenshot URLs by file content.

## Changes

- The viewer build adds the report hash to its script URL. Gallery publication adds the
  image hash to each current, reference, and diff URL.

## Verification

- Before changing publication, port 8443 returned the same report and Mac invite image as
  the local gallery. The earlier phone link omitted the port and pointed to a different app.
- Verified the published index, versioned report, partial iPhone invite, and Mac and iPhone
  request failure images byte-for-byte through the private HTTPS URL on port 8443.
