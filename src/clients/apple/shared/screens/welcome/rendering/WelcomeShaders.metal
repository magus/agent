#include <metal_stdlib>
using namespace metal;

// Shared with WelcomePose and WelcomeScene. Distances within Agent use a 201.2-point tile.
struct Pose {
    float4 head, antenna, left, right;
    float2 gaze;
    float roll, eyes, smile, join, light, tile;
};

struct Scene {
    Pose pose;
    float2 size, center;
    float scale, pixels_per_point, seconds, since_nod;
    float4 create, join;
    float2 expansion, finish;
    float light_mode, tap, orbit_rate, orbit_lead;
    uint orbit_count, ripple_count, show_choices;
    float3 entry_curve;
    float2 orbit_rotation;
};

float square(float x) { return x * x; }
float bell(float x, float width) { return exp(-square(x / width)); }
float glide(float u) {
    u = saturate(u);
    return u * u * u * (10 + u * (6 * u - 15));
}

float noise(uint n) {
    n ^= n >> 16;
    n *= 0x7feb352du;
    n ^= n >> 15;
    n *= 0x846ca68bu;
    n ^= n >> 16;
    return n * 2.3283064e-10f;
}

// Store light in a separate additive pass. The same particles go behind the orbiting
// spheres at the start and in front of the moving hands after the nod.
struct Spark {
    float4 position [[position]];
    float diameter [[point_size]];
    float3 light;
};

Spark spark(constant Scene &s, float2 p, float radius, float3 light) {
    float2 clip = (2 * p / s.size - 1) * float2(1, -1);
    float diameter = max(1.84f, 2 * radius * s.scale * s.pixels_per_point);
    return {float4(clip, 0, 1), diameter, light};
}

float landing(bool primary) { return primary ? CREATE_LANDING : JOIN_LANDING; }

float2 flight(constant Scene &s, bool primary, float seconds) {
    float t = saturate(seconds / landing(primary));
    float u = smoothstep(0.f, 1.f, t);
    float side = primary ? 1 : -1;
    float2 hand = 0.5f * s.size + float2(side * 66.7f, 48) * s.scale + float2(0, NOD_DEPTH);
    float2 end = primary ? s.create.xy : s.join.xy;
    float2 p = mix(hand, end, u);

    // Leave enough room for the outer edge of the pearl on narrow screens.
    float arc = t * square(1 - t);
    float reach = min(s.scale, s.size.x / 390.f);
    p.x += side * (primary ? 96 : 111) * arc * (3 + 9 * t) * reach;
    p.y -= (primary ? 154 : 186) * arc * min(1.f, s.scale);
    p.y += 3 * bell(seconds - landing(primary) - 0.087f, 0.093f);
    return p;
}

vertex Spark trail(
    uint id [[vertex_id]],
    uint index [[instance_id]],
    constant Scene &s [[buffer(0)]],
    device const float4 *paths [[buffer(1)]]
) {
    if (s.since_nod < 0) {
        bool halo = id >= ORBIT_POINTS;
        uint i = halo ? (id - ORBIT_POINTS) * ORBIT_SPACING : id;
        float age = noise(2013 * index + i);
        float t = s.seconds - ORBIT_TRAIL * age;
        uint base = index * s.orbit_count;
        float sample = s.orbit_lead + s.orbit_rate * t;
        float4 path = mix(paths[base + uint(sample)], paths[base + uint(sample) + 1], fract(sample));
        float power = paths[base + uint(s.orbit_lead + s.orbit_rate * s.seconds)].w;
        float scattered = powr(noise(3321 * i + 15), 8.f);
        float2 drift = 2 * float2(noise(4003 * index + i), noise(5003 * index + i + 32)) - 1;
        float2 p = path.xy + age * (4 + 16 * scattered) * drift;
        if (t < 0) {
            float offset = s.entry_curve[index] * square(t);
            if (index == 1) p.y += offset;
            else p.x += offset;
        }
        float2 turn = s.orbit_rotation;
        p = turn * p.x + float2(-turn.y, turn.x) * p.y;
        float warmth = path.z + 0.14f * sin(7 * t + index);
        float3 color = mix(float3(131, 176, 224), float3(245, 180, 112), warmth);
        float gain = halo ? 0.017f : 0.065f + 0.85f * scattered;
        return spark(s, s.center + p * s.scale, halo ? 12 : 1.51f, color * ((1 - age) * power * gain));
    }

    bool primary = index == 0;
    bool halo = id >= FLIGHT_POINTS;
    uint i = halo ? (id - FLIGHT_POINTS) * FLIGHT_SPACING : id;
    float age = noise(i + 231);
    float t = s.since_nod - FLIGHT_TRAIL * age;
    float stop = landing(primary);
    if (t < 0 || t > stop) return {float4(2, 2, 0, 1), 1, float3(0)};

    float2 p = flight(s, primary, t);
    // The oldest end of the trail follows the hand as the tile lifts.
    float hand_motion = s.center.y - (s.size.y * 0.5f + NOD_DEPTH);
    float attached = 1 - smoothstep(0.f, 0.33f, t);
    p.y += hand_motion * attached * (1 - t / max(0.0001f, s.since_nod));
    float scattered = powr(noise(431 * i), 7.f);
    float2 drift = 2 * float2(noise(71 + i * 314), noise(i + 876)) - 1;
    p += drift * (age * (3 + 21 * scattered) * s.scale);
    float power = (1 - age) * (1 - smoothstep(stop - 0.08f, stop + 0.39f, s.since_nod));
    float3 tint = primary ? float3(255, 202, 130) : float3(125, 182, 251);
    float gain = halo ? 0.009f : 0.038f + 0.69f * scattered;
    return spark(s, p, halo ? 12 : 1.16f + scattered * 0.62f, tint * (power * gain));
}

// Sample overlapping strands of a single traveling wave. The wider halos need fewer samples.
vertex Spark burst(uint id [[vertex_id]], constant Scene &s [[buffer(0)]]) {
    constexpr uint strands = STRANDS * SAMPLES;
    constexpr uint halos = HALOS;
    bool halo = id >= strands && id < strands + halos;
    bool dust = id >= strands + halos;
    uint i = id;
    if (halo) i = (id - strands) * HALO_STRIDE;
    if (dust) i = uint(noise(id) * strands);
    float a = (i % STRANDS) * (2 * M_PI_F / STRANDS);
    uint k = halo ? (i / STRANDS) * SAMPLE_STRIDE : i / STRANDS;
    float q = float(k) / (SAMPLES - 1);
    float t = 0.51f + 1.19f * (s.seconds - 1.12f);
    float ca = cos(3 * a + 2.36f * t);
    float cb = sin(5 * a - 1.37f * t);
    float phase = 2 * a + 1.6f * sin(3 * a + t) + 0.54f * sin(8 * a - 3 * t);
    float peak = 20 + 275 * (t - 0.38f) + 14 * ca + 12 * cb + 9 * sin(2 * a - 3 * t);
    float blend = 0.52f + 0.48f * cos(3 * a + 1.82f * t + 0.65f * cb);
    float3 ice = mix(float3(78, 139, 232), float3(137, 214, 252), 0.5f + 0.5f * ca);
    float3 copper = mix(float3(255, 140, 78), float3(250, 221, 165), 0.56f + 0.42f * cb);
    float3 opal = mix(ice, copper, blend);
    float crest = sin(phase + 5.7f * q - 3.1f * t);
    float layer = cos(5 * a + 8 * q + 2 * t);
    float d = peak + 43 - 129 * q + (23 + 13 * q) * crest + 9 * layer;
    if (d < 50) return {float4(2, 2, 0, 1), 1, float3(0)};

    float power = 0.425f * smoothstep(BURST_START, 1.192f, s.seconds) * (1 - smoothstep(1.54f, BURST_END, s.seconds));
    power *= (0.59f - 0.05f * smoothstep(1.f, 2.f, t)) * (1 - 0.44f * ca + 0.31f * cb);
    power *= saturate(peak / 140) * (0.29f + 0.71f * square(1 - q)) * (1 + 0.47f * layer);
    float3 tint = mix(opal, float3(244, 225, 241), 0.35f * square(crest));
    float radius = halo ? 9.4f : 2.2f;
    float gain = halo ? 0.096f : (k < 2 ? 0.31f : 0.11f);
    if (dust) {
        d += 120 * (noise(id * 1492) - 0.53f);
        radius = 0.74f + 1.41f * square(noise(id + 51));
        gain = 0.38f + 1.7f * square(cos(6 * t + 3400 * noise(id + 79)));
    }
    float2 p = s.center + float2(cos(a), sin(a)) * (d * s.scale);
    return spark(s, p, radius, tint * (power * gain));
}

fragment half4 illuminate(Spark point [[stage_in]], float2 uv [[point_coord]]) {
    float2 d = 2 * uv - 1;
    return half4(half3(point.light * square(saturate(1 - dot(d, d)))), 0);
}

// The four spheres and three rounded stems share a smooth surface. Each sample
// returns its normal in xyz and the signed distance to the surface in w.
float4 sphere(float3 delta, float radius) {
    float d = length(delta);
    return float4(delta / max(0.0001f, d), d - radius);
}

float4 fuse(float4 a, float4 b, float width) {
    float h = saturate(0.5f + 0.5f * (b.w - a.w) / width);
    float4 result = mix(b, a, h);
    result.w -= width * h * (1 - h);
    return result;
}

float4 sculpture(float3 p, constant Pose &pose) {
    float3 v = p - pose.head.xyz;
    float4 hit = sphere(v, pose.head.w);
    float4 tips[] = {pose.antenna, pose.left, pose.right};
    for (int i = 0; i < 3; i++) {
        float4 tip = tips[i];
        float4 end = sphere(p - tip.xyz, tip.w);
        if (pose.join > 0) {
            float3 axis = tip.xyz - pose.head.xyz;
            float t = saturate(dot(v, axis) / (0.00001f + dot(axis, axis)));
            float4 stem = sphere(v - axis * t, 7.5f * pose.join);
            end = fuse(end, stem, 14 * pose.join + 0.01f);
        }
        hit = fuse(hit, end, 15 + 3 * pose.join);
    }
    return hit;
}

float3 porcelain(float3 n, float d, constant Pose &pose) {
    float edge = 1 - saturate(n.z);
    float key = dot(n, float3(-0.385f, -0.66f, 0.64f));
    float fill = dot(n, float3(0.82f, -0.05f, 0.53f));
    float shade = saturate(0.475f + 0.468f * key + 0.077f * fill - 0.026f * edge);
    float3 ivory = mix(float3(148, 114, 74), float3(256, 244, 231), shade);
    float bounce = square(edge) * 0.56f + bell(d + 1.18f, 0.81f) * 0.18f;
    ivory = mix(ivory, float3(255, 236, 210), bounce);

    float x = n.x + 0.31f - 0.37f * pose.light - 0.09f * pose.roll;
    float y = n.y + 0.544f - 0.078f * pose.light;
    float panel = max(abs(x + 0.53f * y) - 0.18f, abs(y) - 0.151f);
    float glint = 0.89f * (1 - smoothstep(-0.015f, 0.05f, panel)) + 0.20f * bell(panel, 0.09f);
    glint += 0.53f * bell(n.x + 0.84f + 0.28f * n.y, 0.029f) * bell(n.y + 0.36f, 0.33f);
    glint += 0.60f * bell(edge - 0.32f, 0.024f) * bell(n.y + 0.71f, 0.24f) * (1 - smoothstep(-0.44f, 0.22f, n.x));
    glint += 0.31f * bell(n.x - 0.8f, 0.056f) * bell(n.y + 0.3f, 0.24f);
    ivory = mix(ivory, float3(255), saturate(glint));
    ivory += float3(27, 41, 58) * (pose.light * (0.1f + 0.98f * square(edge) + 0.5f * saturate(fill)));
    ivory += float3(39, 28, 18) * (pose.light * saturate(key) * bell(y - 0.32f, 0.15f));
    return ivory;
}

float3 face(float3 ivory, float2 p, constant Pose &pose, float visibility) {
    float2 q = p - pose.head.xy;
    float u = abs(q.x + pose.roll * q.y - pose.gaze.x + 0.36f) - 17.38f;
    float v = q.y - pose.roll * q.x - pose.gaze.y + 0.84f + pose.smile * (2.28f - 0.083f * u * u);
    float w = 4.76f + 1.45f * pose.smile;
    float h = mix(1.16f + 6.61f * pose.eyes, 1.79f, pose.smile);
    float ellipse = (length(float2(u / w, v / h)) - 1) * min(w, h);
    float rim = visibility * (1 - smoothstep(0.12f, 1.5f, ellipse));
    float3 edge = mix(float3(173, 138, 95), float3(255, 250, 233), saturate(0.5f + 0.5f * v / h));
    float3 onyx = float3(9, 8, 7) + float3(14, 13, 13) * saturate(0.47f + 0.37f * v / h + 0.12f * u / w);
    onyx += float3(50, 46, 40) * (bell(u + 1.75f, 1.32f) * bell(v + 4.3f, 1.36f) * pose.eyes);
    return mix(mix(ivory, edge, rim), onyx, visibility * (1 - smoothstep(-0.35f, 0.39f, ellipse)));
}

float tile_distance(float2 p, float radius) {
    float2 edge = max(0.f, abs(p) - radius * 0.466f);
    return sqrt(length(edge * edge)) - radius * 0.534f;
}

float4 tile(float2 p, constant Scene &s) {
    float amount = s.pose.tile;
    if (amount <= 0 || any(abs(p) > 130)) return 0;

    // Grow from behind the pearl. The tile turns solid while it is still small.
    float radius = 100.6f * mix(0.42f, 1.f, amount);
    amount = smoothstep(0.f, 0.3f, amount);
    float d = tile_distance(p, radius);
    float drop = tile_distance(p - float2(0, 4), radius);
    float shadow = 0.34f * (1 - smoothstep(-9.f, 17.f, drop)) + 0.52f * (1 - smoothstep(-2.f, 3.f, drop));
    float4 behind = float4(0, 0, 0, shadow * amount);
    if (d > 0.35f) return behind;

    uint2 pixel = uint2((p + 130) * s.scale * s.pixels_per_point);
    float grain = noise(pixel.x + pixel.y * 1049) - 0.5f;
    float lit = saturate(0.48f - 0.0019f * p.x - 0.0039f * p.y);
    float v = 18 + 32 * lit + grain * 6 + 8 * square(lit);
    float3 color = float3(v, v + 0.4f, v + 5 * lit);
    float edge = saturate(0.46f - 0.004f * p.y - 0.0018f * p.x);
    float light = s.pose.light;
    color += float3(19, 24, 35) * (light * (0.24f + edge * 0.8f));
    color += float3(25, 17, 12) * (light * bell(p.x + 0.54f * p.y - 115 + 175 * light, 35));
    color += (72 * edge - 21) * smoothstep(-1.06f, -0.22f, d);
    color += float3(150, 125, 105) * (light * bell(d, 0.82f) * (0.58f + 0.4f * cos(0.026f * p.y + 0.02f * p.x + s.seconds * 9)));
    return mix(behind, float4(color, 1), (1 - smoothstep(-0.31f, 0.29f, d)) * amount);
}

float4 agent(float2 p, constant Scene &s, thread float &height) {
    height = 0;
    if (s.seconds >= 0 && any(abs(p) > 210)) return 0;
    float4 behind = tile(p, s);
    float4 sample = sculpture(float3(p, 0), s.pose);
    float d = sample.w;
    if (d > 12) return behind;

    float shadow = 0.6f * (1 - smoothstep(-5.f, 12.f, d)) + 0.22f * (1 - smoothstep(0.f, 5.f, d));
    shadow *= 0.71f + 0.24f * sample.y + 0.09f * sample.x;
    // Contact shadows suit the dark tile. On white they ring each pearl, so keep a soft one below.
    float soft = 0.36f * (1 - smoothstep(-6.f, 12.f, d)) * saturate(0.3f + 0.8f * sample.y);
    shadow = mix(soft, shadow, max(1 - s.light_mode, s.pose.tile));
    shadow *= saturate(s.pose.head.w / 29);
    behind = mix(behind, float4(0, 0, 0, 1), shadow);
    if (d > 0.28f) return behind;

    // Find the front of the surface along the view ray, then shade its normal.
    float z = sqrt(max(0.f, -d * (55 + d)));
    for (int i = 0; i < 5; i++) {
        sample = sculpture(float3(p, z), s.pose);
        z = max(0.f, z - sample.w / max(0.08f, sample.z));
    }
    height = z;
    float3 ivory = porcelain(normalize(sample.xyz), d, s.pose);
    float show = s.seconds < 1.94f ? saturate(2 * s.pose.eyes) : 1;
    // Fine detail loses contrast just below the surface.
    if (!s.show_choices) show *= 1 - smoothstep(0.26f, 0.345f, s.since_nod);
    ivory = face(ivory, p, s.pose, show);
    return mix(behind, float4(ivory, 1), 1 - smoothstep(-0.27f, 0.27f, d));
}

// The tile goes under first. Sample the actual height of the porcelain so
// the hands and antenna follow, with the crown of the head disappearing last.
float4 submerge(float2 p, constant Scene &s) {
    float t = s.since_nod;
    if (t >= 0.52f || any(abs(p) > 140)) return 0;

    float progress = smoothstep(0.f, 0.52f, t);
    float water = mix(-58.f, 63.f, progress) + 0.002f * dot(p, p);
    float slope = bell(water - 5, 24);
    float2 normal = p * rsqrt(dot(p, p) + 225);
    float2 refracted = p + normal * (6 * slope * smoothstep(0.f, 0.12f, t));
    refracted.y -= 9 * progress;

    float height;
    float4 model = agent(refracted, s, height);
    float depth = water - height;
    float visibility = 1 - smoothstep(-8.f, 9.f, depth);
    float glint = bell(depth + 3, 4) * saturate(0.55f - 0.3f * normal.x - 0.4f * normal.y);
    model.rgb += float3(42, 51, 63) * (glint * model.a);
    return model * visibility;
}

// Premultiplied layers use the same 0...255 color values as the study.
float4 over(float4 base, float4 top) {
    return top + base * (1 - top.a);
}

float4 glow(float3 light, float daylight) {
    float peak = max3(light.r, light.g, light.b);
    if (peak < 0.001f) return 0;
    float alpha = saturate(peak / 255);
    if (daylight > 0) {
        alpha = 1 - exp(-peak / 115);
        float3 hue = saturate(1.5f * (light / peak - 0.4f));
        return float4(hue * (255 * alpha), alpha);
    }
    return float4(light, alpha);
}

float4 pearl(float4 base, float2 point, constant Scene &s, bool primary) {
    float t = s.since_nod;
    float finish = primary ? s.finish.x : s.finish.y;
    if (finish >= 1 || t <= 0) return base;
    float4 target = primary ? s.create : s.join;
    float age = t - landing(primary);
    float open = primary ? s.expansion.x : s.expansion.y;
    float fly = smoothstep(0.16f, landing(primary), t);
    float radius = mix(19.4f * s.scale, 15.f * min(1.f, s.scale), fly);
    radius = mix(radius, target.w, glide((age + 0.13f) / 0.545f)) + 4.3f * bell(age - 0.164f, 0.122f);
    float end = (target.z - radius) * open;
    float2 q = point - flight(s, primary, t);
    if (abs(q.y) > 100 || abs(q.x) > end + 100) return base;

    float ax = max(abs(q.x) - end, 0.f);
    float d = length(float2(ax, q.y)) - radius;
    float opacity = smoothstep(0.f, 0.034f, t) * (1 - finish);
    float3 tint = primary ? float3(255, 202, 130) : float3(125, 182, 251);
    float spread = bell(age - 0.34f, 0.34f);
    float glint = bell(abs(q.x) - end, 16);
    float light = 0.16f * bell(d, 16) + 0.07f * bell(d, 43) + spread * glint * 0.21f * bell(d, 11);
    float4 result = over(base, glow(tint * (opacity * light), s.light_mode));
    if (d > 0.41f) return result;

    float2 n = float2(copysign(ax, q.x), q.y) / radius;
    float z = sqrt(saturate(1 - dot(n, n)));
    float key = 0.49f + 0.46f * (-0.4f * n.x - 0.64f * n.y + 0.66f * z);
    float3 stone = mix(float3(137, 104, 72), float3(255, 249, 237), saturate(key));
    float shine = bell(n.x + 0.31f + 0.4f * (n.y + 0.5f), 0.22f) * bell(n.y + 0.5f, 0.17f);
    stone += float3(44, 48, 56) * (shine + 0.48f * square(1 - z));
    if (!primary) {
        float3 blue = float3(153, 196, 237) * saturate(0.35f + key);
        stone = mix(stone, blue, 0.75f * smoothstep(-0.95f, -0.1f, age));
    }

    float solid = primary == (s.light_mode == 0) ? 243 : 22;
    float ink = glide((age + 0.07f) / 0.65f);
    float3 surface = mix(stone, float3(solid), ink);
    if (primary && s.light_mode > 0) {
        // Fading straight from porcelain to black passes through gray. Cool through bronze.
        float3 bronze = tint * float3(0.55f, 0.48f, 0.46f) * (0.7f + 0.45f * key);
        surface = mix(stone, bronze, smoothstep(0.f, 0.45f, ink));
        surface = mix(surface, float3(solid), smoothstep(0.3f, 1.f, ink));
    }
    float edge = 0.55f * bell(d + 0.59f, 0.52f) + 0.24f * glint * bell(d, 9);
    surface += tint * (edge * smoothstep(-0.03f, 0.19f, age) + 0.22f * spread * bell(q.y + radius * 0.77f, 4));
    return mix(result, float4(surface, 1), opacity * (1 - smoothstep(-0.36f, 0.36f, d)));
}

float3 glints(float2 p, constant Scene &s) {
    bool tapped = s.tap < 1;
    float t = tapped ? s.tap - 0.27f : s.seconds - 2.215f;
    if (t < -0.3f || t > 0.7f) return 0;
    float2 wave[] = {float2(112, -68), float2(128, -39), float2(116, -13)};
    float2 spring[] = {float2(-43, -91), float2(30, -110), float2(61, -87)};
    float light = 0;
    for (int i = 0; i < 3; i++) {
        float strength = bell(t - (tapped ? 0.087f : 0.19f) * i, tapped ? 0.107f : 0.126f);
        if (strength < 0.01f) continue;
        float2 center = tapped ? spring[i] + float2(6, -25) * t : wave[i] + float2(8, -12) * t;
        float size = tapped ? 10 - i : (i == 0 ? 12 : 8);
        float2 uv = abs(p - center) / (strength * size);
        float star = exp(-17 * uv.x * uv.y - 2 * dot(uv, uv));
        light += strength * (2.5f * star + 0.08f * exp(-0.6f * dot(uv, uv)));
    }
    return float3(255, 218, 160) * light;
}

vertex float4 screen(uint id [[vertex_id]]) {
    return float4(id == 1 ? 3 : -1, id == 2 ? 3 : -1, 0, 1);
}

fragment half4 compose(
    float4 pixel [[position]],
    constant Scene &s [[buffer(0)]],
    constant float4 *rings [[buffer(1)]],
    texture2d<half, access::read> particles [[texture(0)]]
) {
    float2 point = pixel.xy / s.pixels_per_point;
    float2 p = (point - s.center) / s.scale;
    float3 light = 0;
    if (particles.get_width() > 1) {
        light = float3(particles.read(uint2(pixel.xy)).rgb);
    }
    if (s.seconds >= BURST_START && s.seconds <= BURST_END) {
        float fade = smoothstep(20.f, 105.f, point.y) * smoothstep(0.f, 83.f, s.size.y - point.y);
        float peak = max3(light.r, light.g, light.b);
        light *= fade * 0.97f * rsqrt(1 + square(peak / 234));
    }

    float pulse = 0;
    for (uint i = 0; i < s.ripple_count; ++i) {
        float4 ring = rings[i];
        pulse += ring.w * bell(distance(point, ring.xy) - ring.z, 44);
    }
    float3 tint = mix(float3(255, 150, 31), float3(0, 122, 255), s.light_mode);
    float4 background = float4(tint, 1) * (0.045f * pulse);
    if (s.ripple_count && s.since_nod < 1) {
        // Reflect the two colors from the collision along the inside of the crest.
        float4 wave = rings[0];
        float2 offset = point - wave.xy;
        float radius = length(offset);
        float2 direction = offset / max(1.f, radius);
        float behind = wave.z - radius;
        float incidence = dot(direction, float2(0.8f, 0.6f));
        float gleam = 0.035f * bell(behind - 34, 22) + 0.072f * bell(behind - 29, 3);
        float3 reflection = mix(float3(116, 179, 242), float3(255, 200, 126), 0.5f + 0.5f * incidence);
        background = over(background, float4(reflection, 1) * (wave.w * gleam * (0.17f + square(incidence))));
    }
    float3 wash = float3(51, 37, 27) * (s.pose.light * bell(length(p), 148));
    if (s.since_nod < 0) wash += light;
    float height;
    bool revealing = !s.show_choices && s.since_nod > 0;
    float4 model = revealing ? submerge(p, s) : agent(p, s, height);
    float4 layer = over(over(background, glow(wash, s.light_mode)), model);
    if (s.show_choices && s.since_nod >= 0) {
        float ivory = smoothstep(90.f, 201.f, min3(model.r, model.g, model.b));
        float gain = mix(1.f, 0.44f, ivory);
        float peak = max3(light.r, light.g, light.b);
        float limit = mix(256.f, 38.f, ivory);
        light *= gain * rsqrt(1 + square(peak * gain / limit));
        layer = over(layer, glow(light, s.light_mode * (1 - model.a)));
    }
    layer = over(layer, glow(glints(p, s), s.light_mode));
    if (s.show_choices) {
        layer = pearl(layer, point, s, true);
        layer = pearl(layer, point, s, false);
    }
    return half4(half3(layer.rgb / 255), half(layer.a));
}
