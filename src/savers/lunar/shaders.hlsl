// Lunar Orbit on the graphics card: one pass, every pixel of the screen.
//
// This is `shade` in lunar.rs, line for line, in HLSL. Keep the two the
// same: lunar.rs is the reference, and examples/lunar_check.rs draws a
// frame both ways and compares them.
//
// It began as WGSL (OrbitalRust's spikes/fxlab/src/fx.wgsl, `lunar_real`).
// The port is direct: `textureLoad` becomes `Texture2D.Load`, `fract`
// becomes `frac`, and `fwidth` is the same in both.

// The numbers sent with every frame. Must match `Frame` in gpu.rs field
// for field: the graphics card reads that very block of memory.
cbuffer Frame : register(b0)
{
    // Screen width and height in pixels, then screen pixels per texel, and
    // texels travelled along the track (within one lap).
    float4 size;
    // Contour interval in metres, brightness, which way the ground moves
    // (0 down, 1 up, 2 left, 3 right), and the photo mix (0 contours, 1
    // photo).
    float4 look;
    // The note saying something is missing: its top left corner in pixels,
    // and its width and height (0 when there is no note).
    float4 note;
    // The lander's square: centre x, y and side in pixels, and its frame
    // (heading, with a fraction toward the next); then 1 if it is flying,
    // and how many frames there are.
    float4 lander;
    float4 lander_b;
};

// The heights: 2240 across the track by 5760 along it, half metres, as
// 16-bit signed integers exactly as NASA wrote them.
Texture2D<int> heights : register(t0);
// The photo, in the heights' layout exactly, 0 dark to 1 bright (1 x 1
// when there is none, and then never read: the mix is 0).
Texture2D<float> photo : register(t1);
// The note's letters: how much ink covers each pixel, 0 to 1 (1 x 1 when
// there is no note).
Texture2D<float> letters : register(t2);
// The lander's frames, each directly below the last: textured (RGBA,
// premultiplied) and its blueprint drawing's line coverage.
Texture2D<float4> lander_tex : register(t3);
Texture2D<float> lander_lines : register(t4);
// The still textured frame(s), always: its outline is the blueprint's body.
// (t3 holds the live 3D lander's picture instead, when it is drawn.)
Texture2D<float4> lander_still : register(t5);
SamplerState linear_clamp : register(s0);

// ---- the live 3D lander's own pass (see `Live` in gpu.rs) ----------------

cbuffer LanderFrame : register(b1)
{
    // World to clip, from Blender's camera for the still (OpenGL's clip
    // space, z from -1 to 1).
    row_major float4x4 lander_clip;
    float4 toward_sun;
    // The attitude: the rows of its turn (lander::attitude_matrix).
    float4 turn_x;
    float4 turn_y;
    float4 turn_z;
    // How much of the picture the still's square takes (the rest is room
    // to turn and for the exhaust), a clock in seconds for flicker, and how
    // hot the main engine's bell is (0 to 1).
    float4 live_zoom;
    // The four thruster pods' centres (lander::pods).
    float4 pods[4];
    // Each nozzle: where, and how hard it fires; the way its plume points,
    // and a number of its own (lander::nozzles, lander::jets). The last
    // four are the main engines (lander::ENGINES).
    float4 jet_at[20];
    float4 jet_out[20];
    // Each nozzle's recent exhaust: how much, how old (lander::Pose::puffs).
    float4 jet_puff[20];
};

Texture2D<float4> lander_colour : register(t6);

// Where the four main engines start among the nozzles (jet_at and friends).
static const uint ENGINE_JET = 16;

struct LanderIn
{
    float3 pos : POSITION;
    float3 normal : NORMAL;
    float2 uv : TEXCOORD0;
};

struct LanderOut
{
    float4 pos : SV_Position;
    float3 normal : NORMAL;
    float2 uv : TEXCOORD0;
    // Where on the model, before it is turned: to find the engine bell.
    float3 local : TEXCOORD1;
};

float3 turned(float3 v)
{
    return float3(dot(turn_x.xyz, v), dot(turn_y.xyz, v), dot(turn_z.xyz, v));
}

// A point of the (turned) lander into the live picture.
float4 to_clip(float3 p)
{
    float4 c = mul(lander_clip, float4(p, 1.0));
    c.xy *= live_zoom.x;
    // OpenGL's clip depth runs -1..1, Direct3D's 0..1.
    c.z = c.z * 0.5 + c.w * 0.5;
    return c;
}

// The model's own colours, lit by the same low Sun as the still: a dim
// fill everywhere, the Sun on the faces that look toward it, and a little
// shine where a face looks half way between the Sun and the camera (the
// foil and the white panels catch it). Tuned by eye against the Blender
// still, which has shadows and reflections this lacks.
float3 lit(float3 base, float3 n, float shine_strength)
{
    float sun = saturate(dot(n, toward_sun.xyz));
    // Toward the camera: it looks down from 55 degrees, from the south.
    float3 toward_camera = float3(0.0, -0.5736, 0.8192);
    float3 halfway = normalize(toward_sun.xyz + toward_camera);
    float shine = pow(saturate(dot(n, halfway)), 24.0) * shine_strength;
    return saturate(base * (0.14 + 0.72 * sun) + shine);
}

LanderOut vs_lander(LanderIn i)
{
    LanderOut o;
    o.pos = to_clip(turned(i.pos));
    o.normal = turned(i.normal);
    o.uv = i.uv;
    o.local = i.pos;
    return o;
}

float4 ps_lander(LanderOut i) : SV_Target
{
    float3 base = lander_colour.Sample(linear_clamp, i.uv).rgb;
    float3 c = lit(base, normalize(i.normal), 0.35);
    // The main engines' bells glow as they heat while burning, and as they
    // cool after: dull red when warm, orange when hot, strongest toward
    // their mouths. (Four bells, from 0.61 below the centre to their mouths
    // at 0.78, each about 0.17 across: lander::ENGINES.)
    float heat = live_zoom.z;
    if (heat > 0.0)
    {
        float r = 1e9;
        for (uint e = 0; e < 4; e++)
        {
            r = min(r, length(i.local.xy - jet_at[ENGINE_JET + e].xy));
        }
        float bell = saturate((-i.local.z - 0.60) / 0.16) * (1.0 - smoothstep(0.085, 0.11, r));
        float3 glow = lerp(float3(0.55, 0.06, 0.01), float3(1.0, 0.48, 0.12), heat);
        c = saturate(c + glow * bell * heat * 1.4);
    }
    return float4(c, 1.0);
}

// ---- the thruster pods: a small box on each corner column ---------------

static const float2 QUAD[6] = { float2(-1, -1), float2(1, -1), float2(1, 1), float2(-1, -1), float2(1, 1), float2(-1, 1) };

struct PodOut
{
    float4 pos : SV_Position;
    float3 normal : NORMAL;
};

PodOut vs_pod(uint id : SV_VertexID)
{
    uint pod = id / 36;
    uint face = (id % 36) / 6;
    float2 q = QUAD[id % 6];
    // The face's normal and two edges, in the box's own axes: out from the
    // lander, around it, and up.
    uint axis = face / 2;
    float3 n = float3(axis == 0, axis == 1, axis == 2) * ((face % 2 == 0) ? 1.0 : -1.0);
    float3 u = float3(n.y != 0 || n.z != 0, n.x != 0, 0);
    float3 v = cross(n, u);
    float3 local = (n + u * q.x + v * q.y) * float3(0.026, 0.032, 0.04);
    float3 centre = pods[pod].xyz;
    float3 outward = normalize(float3(centre.xy, 0.0));
    float3 around = float3(-outward.y, outward.x, 0.0);
    float3 p = centre + outward * local.x + around * local.y + float3(0, 0, local.z);
    PodOut o;
    o.pos = to_clip(turned(p));
    o.normal = turned(outward * n.x + around * n.y + float3(0, 0, n.z));
    return o;
}

float4 ps_pod(PodOut i) : SV_Target
{
    // Pale grey thermal paint, a little shinier than the hull.
    return float4(lit(float3(0.62, 0.61, 0.58), normalize(i.normal), 0.5), 1.0);
}

// ---- the thrusters' exhaust ---------------------------------------------
//
// What exhaust really looks like in vacuum (NASA's shuttle RCS
// observations, the Apollo descent films, upper stages filmed in flight):
// the flame itself gives off almost no light. The gas leaves the nozzle,
// expands to a very wide angle and cools at once; neither a hydrogen-oxygen
// main engine nor a hypergolic thruster has soot to glow. What can be seen:
//   - a side jet: at most a brief flash as it lights, and a small cloud of
//     propellant as it fires and a bigger one as it shuts off, white where
//     the Sun catches it, drifting off and fading within half a second;
//   - the main engine: a faint, very wide haze of exhaust where sunlight
//     catches it, and its bell glowing red to orange as it heats (see
//     ps_lander), cooling after it stops.
// Each nozzle is a rectangle along its nozzle's direction, facing the
// camera, and the cloud's shape is worked out per pixel inside it. (A
// tapering quad was tried first: its two triangles shade unevenly, which
// drew a bright streak down one side and a fan with hard straight edges.)

// The main engine's exhaust: how far it can be seen, in model units, and
// how wide the rectangle it is drawn in is, either side, as a share of that.
static const float ENGINE_LENGTH = 1.6;
static const float ENGINE_SPREAD = 0.85;
// A side jet's cloud: how far it drifts and how big it grows over its half
// second, in model units.
static const float PUFF_DRIFT = 0.40;
static const float PUFF_GROWTH = 0.32;
// The live picture's size in pixels (LIVE_SIZE in gpu.rs).
static const float LIVE_PICTURE = 1024.0;
// Exhaust lit by the Sun: ice and propellant droplets, near white.
static const float3 SUNLIT_EXHAUST = float3(0.90, 0.92, 0.95);

struct PlumeOut
{
    float4 pos : SV_Position;
    float2 st : TEXCOORD0;
    // How much exhaust, how old it is, and how hard the nozzle fires now.
    float3 puff : TEXCOORD1;
    float engine : TEXCOORD2;
};

PlumeOut vs_plume(uint id : SV_VertexID)
{
    uint j = id / 6;
    float2 q = QUAD[id % 6];
    float amount = jet_puff[j].x;
    float age = jet_puff[j].y;
    float level = jet_at[j].w;
    bool engine = j >= ENGINE_JET;
    PlumeOut o;
    o.st = float2(q.x, q.y * 0.5 + 0.5);
    o.puff = float3(amount, age, level);
    o.engine = engine ? 1.0 : 0.0;
    if (amount <= 0.0 && level <= 0.0)
    {
        o.pos = float4(0, 0, 0, 0);
        return o;
    }
    float3 at = turned(jet_at[j].xyz);
    float3 out_dir = turned(jet_out[j].xyz);
    // Clip units per model unit, across the picture.
    float scale = length(mul(lander_clip, float4(1, 0, 0, 0)).xy) * live_zoom.x;
    float reach, spread, behind;
    if (engine)
    {
        reach = ENGINE_LENGTH;
        spread = ENGINE_LENGTH * ENGINE_SPREAD;
        behind = 0.08;
    }
    else
    {
        // The cloud has drifted and spread with its age: the rectangle runs
        // from the nozzle to just past it.
        reach = 0.06 + PUFF_DRIFT * age + PUFF_GROWTH * 1.2;
        spread = 0.04 + PUFF_GROWTH * age;
        behind = 0.0;
    }
    float4 a = to_clip(at);
    float4 b = to_clip(at + out_dir * reach);
    float2 axis = b.xy - a.xy;
    float shown = length(axis);
    float2 dir = shown > 1e-5 ? axis / shown : float2(0, 1);
    // Seen end on, exhaust is a round cloud: keep the quad at least as long
    // as it is wide.
    shown = max(shown, spread * scale);
    float2 side = float2(-dir.y, dir.x);
    // Along: from a little behind the nozzle (`behind`, a share of the
    // length) to its end; across: the same width all the way.
    float t = lerp(-behind, 1.0, o.st.y);
    o.st.y = t;
    o.pos = float4(a.xy + dir * shown * t + side * q.x * spread * scale, lerp(a.z, b.z, saturate(t)), 1.0);
    return o;
}

float4 ps_plume(PlumeOut i) : SV_Target
{
    float s = i.st.x, t = i.st.y;
    float amount = i.puff.x, age = i.puff.y, level = i.puff.z;
    float3 colour;
    if (i.engine > 0.5)
    {
        // A vacuum plume's density (the model used for plume impingement):
        // falling as one over the square of the distance from the nozzle,
        // and with the angle off its axis as the cube of its cosine. No
        // edges and no end: a soft lobe, brightest at the nozzle, fading
        // every way, and gone before the rectangle's sides and end.
        // Measured here in plume-lengths from the nozzle.
        float2 p = float2(s * ENGINE_SPREAD, t);
        float r = length(p);
        float along = p.y / max(r, 1e-4);
        float density = pow(saturate(along), 3.0) / (0.15 + 4.0 * r * r);
        density *= 1.0 - smoothstep(0.5, 1.0, r);
        // Four of them overlap: each a little under half as bright as one
        // alone would be.
        colour = SUNLIT_EXHAUST * density * 0.07 * min(amount, 1.0);
    }
    else
    {
        // The cloud: a soft blob that has drifted out from the nozzle with
        // its age, fainter as it spreads.
        float centre = 0.25 + 0.55 * age;
        float d2 = s * s * 2.2 + pow((t - centre) / 0.32, 2.0);
        float cloud = exp(-2.2 * d2) * (1.0 - 0.6 * age);
        colour = SUNLIT_EXHAUST * cloud * 1.1 * min(amount, 1.2);
        // The flash as a pulse lights: only in its first moments (when
        // its level is above 1), a small hot point at the nozzle.
        float flash = saturate(level - 1.0) * 2.0;
        colour += float3(1.0, 0.92, 0.75) * flash * exp(-t * 18.0) * exp(-10.0 * s * s);
    }
    // Fade out near the picture's edges, so a wide haze never ends in a
    // straight cut where the picture does.
    float2 to_edge = min(i.pos.xy, LIVE_PICTURE - i.pos.xy);
    float edge = saturate(min(to_edge.x, to_edge.y) / 90.0);
    return float4(colour * edge, 0.0);
}

static const float3 ICE = float3(0.55, 0.80, 0.92);
static const float3 GROUND = float3(18.0, 22.0, 28.0) / 255.0; // #12161C
static const int STRIP_W = 2240;
static const int STRIP_H = 5760;
static const float GRID_TEXELS = 80.0;

// A triangle that covers the whole screen, made from the vertex number
// alone: no vertex buffer needed.
float4 vs(uint id : SV_VertexID) : SV_Position
{
    float2 corner = float2((id << 1) & 2, id & 2);
    return float4(corner * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}

// One sample in metres: held at the strip's edges across the track,
// wrapped round the Moon along it.
float lola(int2 c)
{
    int x = clamp(c.x, 0, STRIP_W - 1);
    int y = ((c.y % STRIP_H) + STRIP_H) % STRIP_H;
    return heights.Load(int3(x, y, 0)) * 0.5;
}

// Cubic B-spline weights (see `bspline` in lunar.rs).
float4 bspline(float t)
{
    float t2 = t * t;
    float t3 = t2 * t;
    return float4(
        (1.0 - 3.0 * t + 3.0 * t2 - t3) / 6.0,
        (4.0 - 6.0 * t2 + 3.0 * t3) / 6.0,
        (1.0 + 3.0 * t + 3.0 * t2 - 3.0 * t3) / 6.0,
        t3 / 6.0);
}

// Height in metres at a strip position: the bicubic B-spline over the
// sixteen samples round it.
float lola_at(float2 tc)
{
    float2 f0 = floor(tc - 0.5);
    int2 c = int2(f0);
    float2 fr = tc - 0.5 - f0;
    float4 wx = bspline(fr.x);
    float4 wy = bspline(fr.y);
    float h = 0.0;
    [unroll] for (int j = 0; j < 4; j++)
    {
        float row = 0.0;
        [unroll] for (int i = 0; i < 4; i++)
        {
            row += wx[i] * lola(c + int2(i - 1, j - 1));
        }
        h += wy[j] * row;
    }
    return h;
}

// The photo's brightness at a strip position, blended between the four
// texels round it (see `photo_at` in lunar.rs).
float photo_one(int2 c)
{
    int x = clamp(c.x, 0, STRIP_W - 1);
    int y = ((c.y % STRIP_H) + STRIP_H) % STRIP_H;
    return photo.Load(int3(x, y, 0));
}

float photo_at(float2 tc)
{
    float2 f0 = floor(tc - 0.5);
    int2 c = int2(f0);
    float2 w = tc - 0.5 - f0;
    float top = lerp(photo_one(c), photo_one(c + int2(1, 0)), w.x);
    float bottom = lerp(photo_one(c + int2(0, 1)), photo_one(c + int2(1, 1)), w.x);
    return lerp(top, bottom, w.y);
}

// The strip position under a screen point (see `View::texel`).
float2 texel(float2 p)
{
    float2 o = (p - size.xy * 0.5) / size.z;
    float run = size.w;
    float mid = STRIP_W * 0.5;
    int dir = (int)look.z;
    if (dir == 1) return float2(o.x + mid, o.y + run);
    if (dir == 2) return float2(o.y + mid, -o.x - run);
    if (dir == 3) return float2(o.y + mid, -o.x + run);
    return float2(o.x + mid, o.y - run);
}

float4 ps(float4 pos : SV_Position) : SV_Target
{
    // SV_Position is the pixel's centre: (x + 0.5, y + 0.5).
    float2 tc = texel(pos.xy);
    float scale = size.z;
    float interval = look.x;
    float bright = look.y;

    float h = lola_at(tc);
    float f = h / interval;
    // How fast `f` changes from one screen pixel to the next.
    float fw = max(fwidth(f), 0.0001);
    // Lines about 1.5 px wide with a soft edge on both sides.
    float minor = 1.0 - smoothstep(0.30, 1.25, abs(frac(f - 0.5) - 0.5) / fw);
    // Every fifth is an index contour, wider and twice as bright.
    float index = 1.0 - smoothstep(0.70, 1.90, abs(frac(f / 5.0 - 0.5) - 0.5) * 5.0 / fw);
    // Where lines would be closer than about 3 px they merge into a tone.
    float calm = 1.0 - smoothstep(0.30, 0.70, fw);
    float calm5 = 1.0 - smoothstep(0.30, 0.70, fw / 5.0);
    float light = bright * (0.10 * minor * calm + 0.20 * index * calm5);
    light += bright * 0.05 * smoothstep(0.25, 0.9, fw);
    // A faint lift for higher ground.
    light += 0.04 * saturate(h / 9000.0 + 0.5);

    // The photo under the contours, crossfaded: it comes up under them
    // through the first half of the mix, and they go through the second.
    float mixv = saturate(look.w);
    if (mixv > 0.0)
    {
        float contours = 1.0 - smoothstep(0.50, 1.0, mixv);
        float image = smoothstep(0.0, 0.50, mixv);
        light = light * contours + photo_at(tc) * 0.60 * image;
    }

    // The graticule, moving with the ground: a line every 5 degrees,
    // ticked every degree.
    float2 wpx = tc * scale;
    float pitch = GRID_TEXELS * scale;
    float2 g = abs(frac(wpx / pitch - 0.5) - 0.5) * pitch;
    float on_line = 1.0 - smoothstep(0.3, 1.1, min(g.x, g.y));
    float2 sub = abs(frac(wpx / (pitch / 5.0) - 0.5) - 0.5) * (pitch / 5.0);
    // step(edge, x) is 1 where x >= edge: so these are 1 within 4 px of a
    // line, which is what makes the ticks short.
    float tick = (1.0 - smoothstep(0.3, 1.1, sub.x)) * step(g.y, 4.0)
               + (1.0 - smoothstep(0.3, 1.1, sub.y)) * step(g.x, 4.0);
    light += bright * (0.05 * on_line + 0.10 * min(tick, 1.0));

    float3 c = saturate(GROUND + ICE * light);

    // The lander, when it is flying (see `lander::composite`).
    if (lander_b.x > 0.5)
    {
        float2 uv = (pos.xy - lander.xy) / lander.z + 0.5;
        bool in_still = all(uv >= 0.0) && all(uv < 1.0);
        // The live picture is wider than the still's square: the still's
        // square takes `lander_b.w` of it across, the rest is room.
        bool live = lander_b.z > 0.5;
        float zoom = live ? lander_b.w : 1.0;
        float2 live_uv = (uv - 0.5) * zoom + 0.5;
        if (in_still || (live && all(live_uv >= 0.0) && all(live_uv < 1.0)))
        {
            float4 still = float4(0, 0, 0, 0);
            float line_ink = 0.0;
            if (in_still)
            {
                float count = lander_b.y;
                float f0 = floor(lander.w);
                float blend = lander.w - f0;
                float first = fmod(f0, count);
                float second = fmod(f0 + 1.0, count);
                // Keep the sample half a texel inside its own frame, so the
                // blend never reaches into the frame above or below.
                uint tw, th;
                lander_still.GetDimensions(tw, th);
                float v = clamp(uv.y, 0.5 / tw, 1.0 - 0.5 / tw);
                float2 a = float2(uv.x, (first + v) / count);
                float2 b = float2(uv.x, (second + v) / count);
                still = lerp(lander_still.SampleLevel(linear_clamp, a, 0), lander_still.SampleLevel(linear_clamp, b, 0), blend);
                line_ink = lerp(lander_lines.SampleLevel(linear_clamp, a, 0), lander_lines.SampleLevel(linear_clamp, b, 0), blend);
            }
            // The coloured lander: the live 3D picture when it was drawn
            // (one picture, shrunk through its mipmaps to the lander's size
            // on screen), else the still frame.
            float4 tex = still;
            if (live)
            {
                uint lw, lh, levels;
                lander_tex.GetDimensions(0, lw, lh, levels);
                float lod = log2(max(1.0, lw * zoom / lander.z));
                tex = lander_tex.SampleLevel(linear_clamp, live_uv, lod);
            }
            float mix_now = saturate(look.w);
            float image = smoothstep(0.0, 0.5, mix_now);
            float contours = 1.0 - smoothstep(0.5, 1.0, mix_now);
            // The drawing's body darkens the map, the textured lander
            // comes in with the photographs, the lines add ice blue.
            c = lerp(c, GROUND, still.a * contours * 0.75);
            c = c * (1.0 - tex.a * image) + tex.rgb * image;
            c = saturate(c + ICE * 0.6 * line_ink * contours);
        }
    }

    // The note, over everything, as Note::blit does: a dark panel hiding
    // 85% of what is behind it, then the letters in ice blue at 0.55, each
    // pixel as covered as their ink.
    int2 inside = int2(floor(pos.xy - note.xy));
    if (note.z > 0.0 && inside.x >= 0 && inside.y >= 0 && inside.x < (int)note.z && inside.y < (int)note.w)
    {
        float ink = letters.Load(int3(inside, 0));
        c = lerp(c, GROUND, 0.85);
        c = lerp(c, saturate(GROUND + ICE * 0.55), ink);
    }

    return float4(c, 1.0);
}
