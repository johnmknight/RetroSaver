// Gotham Skyline: the part of each frame the graphics card draws.
//
// A shader is a small program the graphics card runs once for EVERY PIXEL,
// all of them at the same time. That suits exactly the jobs that were slow
// on the processor: the drifting sky, the water and the smoke each touch
// millions of pixels every frame, and each pixel's answer depends only on
// where it is and what time it is.
//
// The buildings are still painted by the Rust code (once each, when they
// appear) and arrive here as a finished picture, `canvas`. So do the small
// moving things (flashers, clock hands, the wheel, the airships), as two
// see-through layers. Everything here must give the same picture as the
// Rust functions it mirrors, which are named beside each part; the example
// `gpu_check` compares the two.
//
// A frame takes two passes:
//   1. `ps_scene` draws everything except the water into a hidden picture
//      the size of the scene: canvas, sky, smoke, then layer A on top.
//   2. `ps_final` draws the screen. A pixel of water looks up, in that
//      hidden picture, the place it mirrors; any other pixel copies it.
//      Then layer B (the airships) goes on top, and the fade.
// Two passes because water mirrors the finished scene, and a shader cannot
// read the picture it is in the middle of writing.

cbuffer Frame : register(b0)
{
    float4 size;        // width, height (cells), horizon row, "unit" (cells per design cell)
    float4 clock;       // cloud offset (cells), age (s), smoke time (s), fade (256 = none)
    float4 misc;        // cloud strip width, screen pixels per cell, plume count, cloud strip rows
    uint4 seeds;        // sky grain seed, smooth the edges (1) or not (0), fog seed, -
    uint4 plume_seed;   // texture seed of each plume
    float4 sky_dark;
    float4 sky_red;
    float4 sky_cloud;
    float4 smoke;
    float4 smoke_thin;
    float4 plume_a[4];  // each plume: sx, sy, rise, blow
    float4 plume_b[4];  // each plume: thin, wide, -, -
    float4 fog_a;       // fog: ground row, cells per world unit, wind clock (s), on (1)
    float4 fog_b;       // fog: highest it rises, wind speed, distance between banks, thickest
    float4 fog_c;       // fog: texture cells per world unit, texture width, texture height, -
    float4 fog_colour;
    float4 mist_a;      // mist on the water: nearest, farthest, how high, camera height
    float4 mist_b;      // mist on the water: lens length, middle column, thickest, depth for that
};

// The lasting picture. Its fourth channel is not see-through-ness but a
// tag: 0 = nothing built here, 0.5 = built, 0.75 = built AND nearer than
// the chimney smoke (so it hides smoke), 1 = nearer than the harbour fog
// as well (so it hides that too).
Texture2D<float4> canvas : register(t0);
// How strongly the sky's red shows at each cell, before cloud.
Texture2D<float> glow : register(t1);
// The cloud strip, wider than the picture, its ends joining.
Texture2D<float> mottle : register(t2);
Texture2D<float> streaks : register(t3);
// For each cell: the row it mirrors if it is open water, else 65535.
Texture2D<uint> mirror : register(t4);
// The see-through layers. Their colours are stored already multiplied by
// how solid they are ("premultiplied"), which makes laying one over a
// picture a single multiply-and-add, and lets a beam of light be stored
// as colour with no solidity at all.
Texture2D<float4> layer_a : register(t5);
Texture2D<float4> layer_b : register(t6);
// The hidden picture pass 1 drew.
Texture2D<float4> scene : register(t7);
// The harbour fog's texture strip (`fog_texture` in gotham.rs).
Texture2D<float> fog : register(t8);

// One triangle big enough to cover the whole screen, made from nothing
// but the corner's number: the usual way to "run a shader on every pixel".
float4 vs(uint id : SV_VertexID) : SV_Position
{
    float2 corner = float2((id << 1) & 2, id & 2);
    return float4(corner * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}

// The same repeatable random number as `hash` in gotham.rs, step for step,
// so the grain of the sky is the same grain.
float hash(int x, int y, uint seed)
{
    uint n = ((uint)x * 0x27D4EB2Du) ^ ((uint)y * 0x165667B1u) ^ seed;
    n ^= n >> 15;
    n *= 0x2C1B3C6Du;
    n ^= n >> 12;
    n *= 0x297A2D39u;
    n ^= n >> 15;
    return (float)(n >> 8) / 16777216.0;
}

// `smoke_noise` in gotham.rs.
float noise_layer(float x, float y, uint seed)
{
    float x0 = floor(x), y0 = floor(y);
    float fx = x - x0, fy = y - y0;
    float sx = fx * fx * (3.0 - 2.0 * fx), sy = fy * fy * (3.0 - 2.0 * fy);
    int ix = (int)x0, iy = (int)y0;
    float top = lerp(hash(ix, iy, seed), hash(ix + 1, iy, seed), sx);
    float bottom = lerp(hash(ix, iy + 1, seed), hash(ix + 1, iy + 1, seed), sx);
    return lerp(top, bottom, sy);
}

float smoke_noise(float x, float y, uint seed)
{
    return (noise_layer(x, y, seed) * 2.0 + noise_layer(x * 2.3, y * 2.3, seed + 1u)) / 3.0;
}

// `Scene::sky_colour` in gotham.rs.
float3 sky(int x, int y)
{
    float strip = misc.x;
    // A cloud now at x was at x - offset when the strip was painted.
    float from = fmod((float)x - clock.x, strip);
    if (from < 0.0) from += strip;
    int left = (int)floor(from) % (int)strip;
    float part = from - floor(from);
    int right = (left + 1) % (int)strip;
    int row = min(y, (int)misc.w - 1);
    float m = lerp(mottle.Load(int3(left, row, 0)), mottle.Load(int3(right, row, 0)), part);
    float s = lerp(streaks.Load(int3(left, row, 0)), streaks.Load(int3(right, row, 0)), part);
    float g = glow.Load(int3(x, row, 0));
    float3 colour = lerp(sky_dark.rgb, sky_red.rgb, g * (0.86 + 0.2 * m));
    colour = lerp(colour, sky_cloud.rgb, s * 0.88);
    float grain = (hash(x, y, seeds.x) - 0.5) * 5.0;
    // The Rust code stores colours as whole numbers, rounding down.
    return floor(clamp(colour + grain, 0.0, 255.0));
}

// `Scene::draw_fog` in gotham.rs: how thick the harbour fog is at a cell
// (0 if there is none there). The banks are smooth noise along the
// waterfront, the texture a strip slid along a little faster.
float fog_bank_noise(float s, uint salt)
{
    float i = floor(s), f = s - i;
    f = f * f * (3.0 - 2.0 * f);
    float a = hash((int)i, 7, seeds.z ^ salt);
    return a + (hash((int)i + 1, 7, seeds.z ^ salt) - a) * f;
}

float fog_density(int2 cell)
{
    float scale = fog_a.y, t = fog_a.z, top_most = fog_b.x, wind = fog_b.y, bank_gap = fog_b.z;
    float u = ((float)cell.x + 0.5 - size.x * 0.5) / scale;
    float b = u - t * wind;
    float bank = 0.65 * fog_bank_noise(b / bank_gap, 1u) + 0.35 * fog_bank_noise(b / (bank_gap * 0.37), 2u);
    float top = top_most * (0.45 + 0.55 * bank);
    float height = (fog_a.x - ((float)cell.y + 0.5)) / scale;
    if (height < 0.0 || height > top)
        return 0.0;
    float q = 1.0 - height / top;
    float profile = sqrt(q) * sqrt(sqrt(q));
    float tw = fog_c.y;
    float tx = fmod((u - t * wind * 1.6) * fog_c.x, tw);
    if (tx < 0.0) tx += tw;
    int tx0 = (int)floor(tx) % (int)tw, tx1 = (tx0 + 1) % (int)tw;
    int ty = min((int)((height / top_most) * (fog_c.z - 1.0)), (int)fog_c.z - 1);
    float wisp = lerp(fog.Load(int3(tx0, ty, 0)), fog.Load(int3(tx1, ty, 0)), tx - floor(tx));
    float density = min(fog_b.w * profile * (0.45 + 0.55 * wisp) * (0.7 + 0.3 * bank), 0.85);
    return density > 0.004 ? density : 0.0;
}

// `Scene::mist_over` in gotham.rs: the colour of open water at a cell, seen
// through the mist lying on it.
float3 mist_over(int2 cell, float3 colour)
{
    float below = (float)cell.y + 0.5 - size.z;
    if (below <= 0.0)
        return colour;
    float near_z = mist_a.x, far_z = mist_a.y, high = mist_a.z, eye = mist_a.w;
    float focal = mist_b.x;
    float water_z = focal * eye / below;
    float enter = water_z * (eye - high) / eye;
    float through = min(water_z, far_z) - max(enter, near_z);
    if (through <= 0.0)
        return colour;
    float t = fog_a.z, wind = fog_b.y, bank_gap = fog_b.z;
    float across = ((float)cell.x + 0.5 - mist_b.y) / focal * water_z;
    float b = across - t * wind;
    float bank = 0.65 * fog_bank_noise(b / bank_gap, 1u) + 0.35 * fog_bank_noise(b / (bank_gap * 0.37), 2u);
    float tw = fog_c.y;
    float tx = fmod((across - t * wind * 1.3) * fog_c.x, tw);
    if (tx < 0.0) tx += tw;
    int tx0 = (int)floor(tx) % (int)tw, tx1 = (tx0 + 1) % (int)tw;
    int ty = (int)(clamp((water_z - near_z) / (far_z - near_z), 0.0, 1.0) * (fog_c.z - 1.0));
    float wisp = lerp(fog.Load(int3(tx0, ty, 0)), fog.Load(int3(tx1, ty, 0)), tx - floor(tx));
    float density = mist_b.z * (1.0 - exp(-through / mist_b.w)) * (0.35 + 0.65 * wisp) * (0.5 + 0.5 * bank);
    return lerp(colour, fog_colour.rgb, density);
}

// PASS 1: everything but the water.
float4 ps_scene(float4 position : SV_Position) : SV_Target
{
    int2 cell = int2(position.xy);
    float4 base = canvas.Load(int3(cell, 0));
    float3 colour = base.rgb * 255.0;

    // Open sky: nothing built here, and above the horizon.
    if (base.a < 0.25 && (float)cell.y + 0.5 <= size.z)
        colour = sky(cell.x, cell.y);

    // Chimney smoke (`Scene::draw_smoke`), unless something nearer than
    // the smoke stands here.
    if (base.a < 0.75)
    {
        for (int n = 0; n < (int)misc.z; n++)
        {
            float sx = plume_a[n].x, sy = plume_a[n].y, rise = plume_a[n].z, blow = plume_a[n].w;
            float thin = plume_b[n].x, wide = plume_b[n].y;
            if (cell.x < (int)(sx - thin) || cell.x > (int)(sx + blow))
                continue;
            float px = (float)cell.x + 0.5;
            float along = min(pow(max(px - sx, 0.0) / blow, 1.0 / 1.3), 1.0);
            float centre = sy - rise * pow(along, 0.6);
            float half_width = thin + (wide - thin) * along;
            float a = max(along, 1e-3);
            float climb = (rise * 0.6 * pow(a, -0.4)) / (blow * 1.3 * pow(a, 0.3));
            float tall = half_width * min(sqrt(1.0 + climb * climb), 3.5);
            if (cell.y < max((int)(centre - tall), 0) || cell.y > (int)min(centre + tall, sy))
                continue;
            float from_centre = (float)cell.y + 0.5 - centre;
            float off = abs(from_centre / tall);
            float puff = smoke_noise(along * 9.0 - clock.z * 0.4, from_centre / (wide * 0.5), plume_seed[n]);
            float body = smoothstep(0.0, 0.35, (1.0 - off) + (puff - 0.55) * 1.1);
            float thickness = body * pow(1.0 - along, 0.6);
            if (thickness > 0.01)
                colour = lerp(colour, lerp(smoke_thin.rgb, smoke.rgb, thickness), min(thickness * 0.95, 1.0));
        }
    }

    // The harbour fog, unless something nearer than it stands here.
    if (fog_a.w > 0.5 && base.a < 0.9)
    {
        float density = fog_density(cell);
        if (density > 0.0)
            colour = floor(lerp(colour, fog_colour.rgb, density));
    }

    // The moon, flashers, wheel and clock hands.
    float4 over = layer_a.Load(int3(cell, 0));
    colour = over.rgb * 255.0 + colour * (1.0 - over.a);
    return float4(colour / 255.0, 1.0);
}

// SMOOTHING THE EDGES.
//
// The buildings are painted cell by cell, so a slanting edge is a
// staircase: each cell is wholly tower or wholly sky. The cure used here
// (known as FXAA) works on the finished picture and needs to know nothing
// about what is in it:
//   1. Look at the brightness of the four cells diagonally around this
//      one. If they are all much alike, this is not an edge: leave it.
//   2. Otherwise the differences between them say which way the edge
//      RUNS. (Brighter above than below means an edge running across.)
//   3. Average a few samples taken ALONG the edge, half a cell and more
//      to each side. Along a staircase that mixes each step with the
//      next, which is exactly what smooths it; across the edge nothing
//      is mixed, so the edge stays sharp.
//   4. If that average came out darker or brighter than anything nearby,
//      it reached too far and picked up something else: use the shorter
//      average instead.
// "Samples" between cells are blends of the cells around them, which the
// graphics card does itself when asked through a `SamplerState`.
SamplerState between_cells : register(s0);

float brightness(float3 c)
{
    return dot(c, float3(0.299, 0.587, 0.114));
}

float3 scene_at(int2 cell)
{
    float3 here = scene.Load(int3(cell, 0)).rgb;
    if (seeds.y == 0u)
        return here;
    float2 step = 1.0 / size.xy;
    float2 at = ((float2)cell + 0.5) * step;
    float nw = brightness(scene.SampleLevel(between_cells, at + float2(-1.0, -1.0) * step, 0).rgb);
    float ne = brightness(scene.SampleLevel(between_cells, at + float2(1.0, -1.0) * step, 0).rgb);
    float sw = brightness(scene.SampleLevel(between_cells, at + float2(-1.0, 1.0) * step, 0).rgb);
    float se = brightness(scene.SampleLevel(between_cells, at + float2(1.0, 1.0) * step, 0).rgb);
    float mid = brightness(here);
    float darkest = min(mid, min(min(nw, ne), min(sw, se)));
    float brightest = max(mid, max(max(nw, ne), max(sw, se)));
    // 1. Not an edge (this also leaves the paper grain alone).
    if (brightest - darkest < max(0.04, brightest * 0.125))
        return here;
    // 2. Which way the edge runs.
    float2 along = float2(-((nw + ne) - (sw + se)), (nw + sw) - (ne + se));
    float least = max((nw + ne + sw + se) * 0.25 * 0.125, 1.0 / 128.0);
    along = clamp(along / (min(abs(along.x), abs(along.y)) + least), -6.0, 6.0) * step;
    // 3. Averages along it: a short one and a longer one.
    float3 shorter = 0.5 * (scene.SampleLevel(between_cells, at + along * (1.0 / 3.0 - 0.5), 0).rgb
                          + scene.SampleLevel(between_cells, at + along * (2.0 / 3.0 - 0.5), 0).rgb);
    float3 longer = shorter * 0.5 + 0.25 * (scene.SampleLevel(between_cells, at - along * 0.5, 0).rgb
                                          + scene.SampleLevel(between_cells, at + along * 0.5, 0).rgb);
    // 4. Did the longer one reach too far?
    float got = brightness(longer);
    return (got < darkest || got > brightest) ? shorter : longer;
}

// PASS 2: the screen.
float4 ps_final(float4 position : SV_Position) : SV_Target
{
    // Which cell is this screen pixel part of?
    int2 cell = min(int2(position.xy) / (int)misc.y, int2(size.xy) - 1);
    float3 colour;
    uint mirrored = mirror.Load(int3(cell, 0));
    if (mirrored != 65535u)
    {
        // Water (the end of `Scene::render_scene`): fetch the row this
        // cell mirrors, from a column shifted by the ripple.
        float x = (float)cell.x, y = (float)cell.y;
        float below = y + 0.5 - size.z;
        float near = clamp(below / (size.y - size.z), 0.0, 1.0);
        float rx = x / size.w, ry = y / size.w;
        float wobble = (sin(ry * 1.9 + clock.y * 1.6) + sin(ry * 0.7 - clock.y * 0.9 + rx * 0.08))
            * (0.3 + 1.3 * near) * size.w;
        int from_x = (int)clamp(floor(x + wobble + 0.5), 0.0, size.x - 1.0);
        float3 seen = floor(scene_at(int2(from_x, (int)mirrored)) * 255.0 + 0.5);
        // Water gives back only part of the light, less so close to.
        float keep = 0.66 - 0.22 * near;
        colour = seen * keep + float3(2.0, 3.0, 8.0);
        // The mist lying on the water.
        if (fog_a.w > 0.5)
            colour = mist_over(cell, colour);
    }
    else
    {
        colour = scene_at(cell) * 255.0;
    }

    // The airships and their searchlights.
    float4 over = layer_b.Load(int3(cell, 0));
    colour = over.rgb * 255.0 + colour * (1.0 - over.a);

    // Fading in at the start of a city and out at its end.
    colour = floor(clamp(colour, 0.0, 255.0) + 0.001);
    if (clock.w < 256.0)
        colour = floor(colour * clock.w / 256.0);
    return float4((colour + 0.25) / 255.0, 1.0);
}
