import Metal

/// The light pass accumulates translucent particles. The final pass draws Agent
/// and the two moving pearls over the native title and background.
final class WelcomeRenderer {
    let device: MTLDevice
    private let queue: MTLCommandQueue
    private let orbit_buffer: MTLBuffer
    private let trail: MTLRenderPipelineState
    private let burst: MTLRenderPipelineState
    private let surface: MTLRenderPipelineState
    private var light_map: MTLTexture?

    init(device: MTLDevice, source: String) throws {
        self.device = device
        let sample_list = WelcomeOrbit.path_list.flatMap(\.sample_list)
        let bytes = sample_list.count * MemoryLayout<SIMD4<Float>>.stride

        guard let queue = device.makeCommandQueue(),
            let buffer = device.makeBuffer(bytes: sample_list, length: bytes)
        else { throw RenderError.out_of_memory }

        self.queue = queue
        orbit_buffer = buffer

        let library = try device.makeLibrary(source: source, options: Self.shader_options())
        func pipeline(vertex: String, fragment: String, additive: Bool) throws -> MTLRenderPipelineState {
            let descriptor = MTLRenderPipelineDescriptor()
            descriptor.vertexFunction = library.makeFunction(name: vertex)
            descriptor.fragmentFunction = library.makeFunction(name: fragment)
            let color = descriptor.colorAttachments[0]!
            color.pixelFormat = additive ? .rgba16Float : .bgra8Unorm
            color.isBlendingEnabled = additive
            color.destinationRGBBlendFactor = .one
            return try device.makeRenderPipelineState(descriptor: descriptor)
        }

        trail = try pipeline(vertex: "trail", fragment: "illuminate", additive: true)
        burst = try pipeline(vertex: "burst", fragment: "illuminate", additive: true)
        surface = try pipeline(vertex: "screen", fragment: "compose", additive: false)
    }

    func draw(
        scene: WelcomeScene,
        ripple_list: [WelcomeRipple] = [],
        into texture: MTLTexture
    ) throws -> MTLCommandBuffer {
        guard let commands = queue.makeCommandBuffer() else { throw RenderError.out_of_memory }

        var frame = scene
        let orbiting = scene.seconds < WelcomeOrbit.end
        let colliding = WelcomeTiming.burst.contains(scene.seconds)
        let trail_end = WelcomeTiming.landing.y + WelcomeTiming.flight_trail
        let flying = scene.show_choices != 0 && scene.since_nod > 0 && scene.since_nod <= trail_end
        let lighting = orbiting || colliding || flying

        let lights = try light_texture(width: lighting ? texture.width : 1, height: lighting ? texture.height : 1)
        if lighting {
            let encoder = try pass(commands: commands, target: lights, clear: true)
            encoder.setVertexBytes(&frame, length: MemoryLayout<WelcomeScene>.stride, index: 0)
            if orbiting || flying {
                encoder.setRenderPipelineState(trail)
                encoder.setVertexBuffer(orbit_buffer, offset: 0, index: 1)
                let particles = orbiting ? Self.orbit_particles : Self.flight_particles
                encoder.drawPrimitives(
                    type: .point,
                    vertexStart: 0,
                    vertexCount: particles.total,
                    instanceCount: orbiting ? WelcomeOrbit.path_list.count : 2
                )
            }
            if colliding {
                encoder.setRenderPipelineState(burst)
                let count = Self.strands * Self.samples + Self.halos + 10_000
                encoder.drawPrimitives(type: .point, vertexStart: 0, vertexCount: count)
            }
            encoder.endEncoding()
        }

        // Use the final Metal pass for the glow. Starting another Canvas gradient
        // on the first ripple can stall the nod.
        frame.ripple_count = UInt32(ripple_list.count)
        var ring_list = ripple_list.map { ripple in
            SIMD4(Float(ripple.center.x), Float(ripple.center.y), ripple.radius, ripple.strength)
        }
        if ring_list.isEmpty { ring_list.append(.zero) }

        let ring_bytes = MemoryLayout<SIMD4<Float>>.stride * ring_list.count
        let encoder = try pass(commands: commands, target: texture, clear: false)
        encoder.setRenderPipelineState(surface)
        encoder.setFragmentBytes(&frame, length: MemoryLayout<WelcomeScene>.stride, index: 0)
        encoder.setFragmentBytes(ring_list, length: ring_bytes, index: 1)
        encoder.setFragmentTexture(lights, index: 0)
        encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        encoder.endEncoding()
        return commands
    }

    func release_lights() {
        light_map = nil
    }

    // Each trail includes a second, sparser set of halos. Metal uses the same counts
    // to tell the halo vertices apart from the brighter particles.
    private struct Trail {
        let count: Int
        let spacing: Int
        var total: Int { count + (count + spacing - 1) / spacing }
    }

    private static let orbit_particles = Trail(count: 1300, spacing: 9)
    private static let flight_particles = Trail(count: 1700, spacing: 5)
    private static let strands = 1340
    private static let samples = 104
    private static let halo_stride = 4
    private static let sample_stride = 5
    private static let halos = (strands / halo_stride) * ((samples + sample_stride - 1) / sample_stride)

    private static func shader_options() -> MTLCompileOptions {
        let options = MTLCompileOptions()
        options.preprocessorMacros = [
            "ORBIT_POINTS": orbit_particles.count as NSNumber,
            "ORBIT_SPACING": orbit_particles.spacing as NSNumber,
            "FLIGHT_POINTS": flight_particles.count as NSNumber,
            "FLIGHT_SPACING": flight_particles.spacing as NSNumber,
            "STRANDS": strands as NSNumber,
            "SAMPLES": samples as NSNumber,
            "HALOS": halos as NSNumber,
            "HALO_STRIDE": halo_stride as NSNumber,
            "SAMPLE_STRIDE": sample_stride as NSNumber,
            "BURST_START": "\(WelcomeTiming.burst.lowerBound)f" as NSString,
            "BURST_END": "\(WelcomeTiming.burst.upperBound)f" as NSString,
            "ORBIT_TRAIL": "\(WelcomeOrbit.trail_duration)f" as NSString,
            "FLIGHT_TRAIL": "\(WelcomeTiming.flight_trail)f" as NSString,
            "CREATE_LANDING": "\(WelcomeTiming.landing.x)f" as NSString,
            "JOIN_LANDING": "\(WelcomeTiming.landing.y)f" as NSString,
            "NOD_DEPTH": "\(WelcomeTiming.nod_depth)f" as NSString,
        ]
        return options
    }

    private func light_texture(width: Int, height: Int) throws -> MTLTexture {
        if let light_map, light_map.width == width, light_map.height == height { return light_map }

        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .rgba16Float, width: width, height: height, mipmapped: false
        )
        descriptor.usage = [.renderTarget, .shaderRead]
        descriptor.storageMode = .private
        guard let texture = device.makeTexture(descriptor: descriptor) else { throw RenderError.out_of_memory }
        light_map = texture
        return texture
    }

    private func pass(
        commands: MTLCommandBuffer,
        target: MTLTexture,
        clear: Bool
    ) throws -> MTLRenderCommandEncoder {
        let descriptor = MTLRenderPassDescriptor()
        let color = descriptor.colorAttachments[0]!
        color.texture = target
        color.loadAction = clear ? .clear : .dontCare
        color.storeAction = .store
        guard let encoder = commands.makeRenderCommandEncoder(descriptor: descriptor) else {
            throw RenderError.out_of_memory
        }
        return encoder
    }

    private enum RenderError: Error {
        case out_of_memory
    }
}
