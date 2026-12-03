import type { Rect, Report } from "./board_layout"

type DrawOptions = {
  context: CanvasRenderingContext2D
  path: string
  bounds: Rect
  pixel_scale: number
}

type ImageLevel = HTMLImageElement | ImageBitmap

// Keep transparent window corners on the same background at every zoom level.
const backdrop = "#2c3037"

export class CaptureImages extends EventTarget {
  private readonly levels_by_path = new Map<string, ImageLevel[]>()

  constructor(report: Report) {
    super()
    const path_set = new Set<string>()
    for (const capture of Object.values(report.captures)) {
      const source = capture.current ?? capture.reference
      if (source) path_set.add(source.path)
    }

    // Share one queue to limit how many Retina PNGs decode at once.
    const paths = path_set.values()
    for (let i = 0; i < 4; i++) void this.load(paths)
  }

  draw(options: DrawOptions) {
    const level_list = this.levels_by_path.get(options.path)
    if (!level_list) return false

    const { context, bounds } = options
    const pixel_width = bounds.width * options.pixel_scale
    const reduction = Math.log2(level_list[0].width / pixel_width)
    const level = Math.max(0, Math.min(level_list.length - 1, reduction))
    const finer_index = Math.floor(level)
    const blend = level - finer_index

    if (finer_index === 0) {
      context.fillStyle = backdrop
      context.fillRect(bounds.x, bounds.y, bounds.width, bounds.height)
    }
    context.drawImage(level_list[finer_index], bounds.x, bounds.y, bounds.width, bounds.height)

    if (blend > 0) {
      context.globalAlpha = blend
      context.drawImage(level_list[finer_index + 1], bounds.x, bounds.y, bounds.width, bounds.height)
      context.globalAlpha = 1
    }
    return true
  }

  private async load(paths: IterableIterator<string>) {
    const surface = new OffscreenCanvas(1, 1)
    const context = surface.getContext("2d", { alpha: false })

    for (const path of paths) {
      const image = new Image()
      image.src = path
      try {
        await image.decode()
      } catch (error) {
        console.error("Failed to decode gallery image", path, error)
        continue
      }

      // Keep the browser's original for close views. Only the smaller sizes need copies.
      const level_list: ImageLevel[] = [image]
      if (context) {
        try {
          let source: ImageLevel = image
          while (Math.max(source.width, source.height) > 8) {
            surface.width = Math.max(1, Math.floor(source.width / 2))
            surface.height = Math.max(1, Math.floor(source.height / 2))
            context.fillStyle = backdrop
            context.fillRect(0, 0, surface.width, surface.height)
            context.drawImage(source, 0, 0, surface.width, surface.height)

            source = surface.transferToImageBitmap()
            level_list.push(source)
          }
        } catch (error) {
          console.error("Failed to resize gallery image", path, error)
        }
      }
      this.levels_by_path.set(path, level_list)
      this.dispatchEvent(new Event("load"))
    }
  }
}
