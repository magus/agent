# Screen gallery

> For first-time setup, see [docs/tests/tests.md](../../../docs/tests/tests.md).

1. **Run the tests** from the repository root in your usual macOS login.

   ```sh
   tests/run.sh
   ```

2. **Open the gallery.** Near the end of the output, find the line beginning with `Gallery:`.
   Open that `index.html` file in your browser. A capture mismatch fails the test but still
   produces a gallery.

3. **Review the change.** Click the changed Mac or iPhone capture. **Before** is the saved
   reference. **After** is the image from this run. Drag the divider to compare them, or
   select **Diff** to highlight changed pixels.

4. **Update an expected change.** Copy the reviewed **After** image into [screens](screens/),
   keeping its path relative to the gallery directory. Repeat for each capture you want to accept.

   Set `gallery` to the directory containing the `index.html` you opened. Set `image` to the
   capture’s path inside it, ending in `macos.png` or `iphone.png`.

   ```sh
   gallery='/path/to/run/gallery'
   image='section/flow/state/macos.png'
   mkdir -p "tests/ui/screen_gallery/screens/$(dirname "$image")"
   cp "$gallery/$image" "tests/ui/screen_gallery/screens/$image"
   ```

   For a new capture, the same command creates its first reference. For an unexpected change,
   fix the UI and keep the existing reference.

5. **Verify the update.** Run the suite again and confirm the reviewed captures match.

   ```sh
   tests/run.sh
   ```
