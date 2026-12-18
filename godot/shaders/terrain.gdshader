// The land as one continuous surface.
//
// The places are rounded areas, the ways between them trails; their edges
// are warped by noise so the coast is ragged, not ruled. Each area shows its
// ground from the ground atlas (the 4x4 ground sheet), tiled mirrored so the
// repeats have no seams, and broken up by large soft variation. Beyond the
// land is the biome's wild ground (the sea, lava, the dark of the deep),
// which moves if it is water or fire, with foam or a glowing rim at the edge.
shader_type canvas_item;

uniform sampler2D atlas : filter_linear_mipmap, repeat_disable;
uniform sampler2D noise : filter_linear, repeat_enable;
uniform vec4 areas[32];
uniform float area_ground[32];
uniform int area_count = 0;
uniform vec4 trails[48];
// 0: a trail of dirt. 1: a water crossing, open. 2: a water crossing, shut.
uniform float trail_kind[48];
uniform int trail_count = 0;
uniform float beyond_ground = 3.0;
uniform float path_ground = 15.0;
uniform float crossing_ground = 2.0;
// 0: still ground. 1: water. 2: fire. 3: the dark.
uniform int beyond_kind = 1;
uniform float tile_size = 420.0;
uniform float trail_width = 44.0;
uniform float corner = 90.0;

varying vec2 world;

void vertex() {
	world = VERTEX;
}

float n(vec2 p, float scale) {
	return texture(noise, p * scale).r;
}

vec3 ground(float index, vec2 p) {
	vec2 cell = vec2(mod(index, 4.0), floor(index / 4.0));
	vec2 uv = abs(fract(p / tile_size * 0.5) * 2.0 - 1.0);
	uv = mix(vec2(0.035), vec2(0.965), uv);
	return texture(atlas, (cell + uv) / 4.0).rgb;
}

float rounded_box(vec2 p, vec4 rect, float radius) {
	vec2 half_size = rect.zw * 0.5;
	vec2 q = abs(p - (rect.xy + half_size)) - (half_size - radius);
	return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
}

float segment(vec2 p, vec2 a, vec2 b) {
	vec2 pa = p - a;
	vec2 ba = b - a;
	float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1.0), 0.0, 1.0);
	return length(pa - ba * h);
}

void fragment() {
	vec2 p = world;
	vec2 warp = (vec2(n(p, 0.0006), n(p + vec2(917.0, 311.0), 0.0006)) - 0.5) * 140.0;
	warp += (vec2(n(p, 0.003), n(p + vec2(57.0, 803.0), 0.003)) - 0.5) * 26.0;
	vec2 q = p + warp;

	float land = 1e9;
	float land_ground = beyond_ground;
	for (int i = 0; i < area_count; i++) {
		float d = rounded_box(q, areas[i], corner);
		if (d < land) {
			land = d;
			land_ground = area_ground[i];
		}
	}
	float path = 1e9;
	float crossing = 1e9;
	float shut = 1e9;
	for (int i = 0; i < trail_count; i++) {
		float d = segment(q, trails[i].xy, trails[i].zw) - trail_width;
		if (trail_kind[i] < 0.5) {
			path = min(path, d);
		} else if (trail_kind[i] < 1.5) {
			crossing = min(crossing, d);
		} else {
			shut = min(shut, d);
		}
	}

	// Beyond the land.
	vec2 drift = vec2(TIME * 7.0, TIME * 3.5);
	vec3 colour = ground(beyond_ground, p + (beyond_kind == 1 || beyond_kind == 2 ? drift : vec2(0.0)));
	if (beyond_kind == 1) {
		float swell = n(p + drift * 3.0, 0.0018);
		colour *= mix(0.72, 0.95, swell);
	} else if (beyond_kind == 2) {
		float pulse = 0.85 + 0.25 * sin(TIME * 1.3 + n(p, 0.002) * 9.0);
		colour *= pulse;
	} else if (beyond_kind == 3) {
		colour *= 0.32;
	} else {
		colour *= 0.62;
	}

	// The coast: walkable ground is land and open trails.
	float shore = min(land, path);
	float landed = smoothstep(5.0, -5.0, shore);
	vec3 soil = ground(path_ground, p) * vec3(0.92, 0.82, 0.68);
	vec3 surface = ground(land_ground, p);
	// Large soft patches so the tiling never reads.
	surface *= 0.86 + 0.26 * n(p, 0.0011);
	float on_path = smoothstep(4.0, -10.0, path) * smoothstep(-30.0, 20.0, land);
	surface = mix(surface, soil, on_path);
	// Darker toward the coast, as if the ground falls away.
	surface *= mix(0.7, 1.0, smoothstep(0.0, 46.0, -shore));

	// Water crossings: shallows when open, deep when the tide is in.
	float wading = smoothstep(4.0, -4.0, crossing) * (1.0 - landed);
	vec3 shallows = ground(crossing_ground, p + drift) * (0.95 + 0.1 * n(p + drift * 2.0, 0.004));
	colour = mix(colour, shallows, wading);
	float flooded = smoothstep(4.0, -4.0, shut) * (1.0 - landed);
	colour = mix(colour, colour * vec3(0.8, 0.95, 1.15), flooded * 0.6);

	// What lies at the edge.
	float rim = smoothstep(26.0, 2.0, shore) * smoothstep(-3.0, 3.0, shore);
	if (beyond_kind == 1) {
		float foam = rim * (0.55 + 0.45 * sin(TIME * 2.2 + n(p, 0.012) * 12.0));
		colour = mix(colour, vec3(0.92, 0.96, 0.98), foam * 0.7);
	} else if (beyond_kind == 2) {
		colour += vec3(1.0, 0.45, 0.1) * rim * 0.6;
	} else {
		colour *= 1.0 - smoothstep(40.0, 0.0, shore) * 0.45 * step(0.0, shore);
	}
	colour = mix(colour, surface, landed);
	COLOR = vec4(colour, 1.0);
}
