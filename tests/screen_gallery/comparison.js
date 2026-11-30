// Both captures share a pixel origin, including when their dimensions differ.
for (const dialog of document.querySelectorAll("dialog")) {
  const viewport = dialog.querySelector(".viewport");
  const frame = viewport.querySelector(".frame");
  const images = frame.querySelectorAll("img");
  const split = frame.querySelector(".split");
  const diff = dialog.querySelector(".show-diff");
  const markers = dialog.querySelector(".show-markers");

  function showSplit(value) {
    split.value = value;
    const fraction = Number(split.value) / Number(split.max);
    const offset = 16 * fraction - 8;
    frame.style.setProperty("--split", `calc(${100 * fraction}% + ${offset}px)`);
    split.setAttribute("aria-valuetext", Math.round(100 * fraction) + "% before");
    if (diff) diff.checked = false;
    frame.classList.remove("diff");
  }

  split.addEventListener("input", () => showSplit(split.value));
  dialog.querySelector(".before").addEventListener("click", () => showSplit(split.max));
  dialog.querySelector(".after").addEventListener("click", () => showSplit(split.min));
  diff?.addEventListener("change", () => frame.classList.toggle("diff", diff.checked));
  markers?.addEventListener("change", () => frame.classList.toggle("hide-markers", !markers.checked));
  showSplit(split.value);

  function fit() {
    if (!dialog.open) return;
    const width = Math.max(...Array.from(images, image => image.naturalWidth));
    const height = Math.max(...Array.from(images, image => image.naturalHeight));
    if (!width || !height) return;

    const scale = Math.min(viewport.clientWidth / width, viewport.clientHeight / height);
    frame.style.width = width * scale + "px";
    frame.style.height = height * scale + "px";
    for (const image of images) image.style.width = image.naturalWidth * scale + "px";
    for (const marker of frame.querySelectorAll(".marker")) {
      const {x, y, w, h} = marker.dataset;
      marker.style.left = (Number(x) + Number(w) / 2) * scale + "px";
      marker.style.top = (Number(y) + Number(h) / 2) * scale + "px";
      marker.style.width = w * scale + "px";
      marker.style.height = h * scale + "px";
    }
  }

  for (const image of images) image.addEventListener("load", fit);
  new ResizeObserver(fit).observe(viewport);
}
