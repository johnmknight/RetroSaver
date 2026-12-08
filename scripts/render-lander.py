r"""Render Lunar Orbit's lander and pack the frames for the saver.

Run in background Blender. The model is opened read-only and never saved:

    "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" -b <model.blend> ^
        --python scripts\render-lander.py -- assets\lunar\lander_frames.bin

The model is John's own lander (made with Meshy, December 2026); its
.blend is 353 MB and lives outside the repository. Only the packed frames
are committed.

WHAT IT RENDERS
  The lander turned to FRAMES headings (360 / FRAMES degrees apart), seen
  from above at ELEVATION degrees by an orthographic camera (so it is the
  same size at every heading), each heading twice:
    - TEXTURED: the model as it is, lit by a low Sun, on a transparent
      background (the photo view's lander);
    - LINES: a blueprint of it. The mesh is simplified to about 40,000
      triangles (an AI-made mesh has millions of tiny facets, every edge of
      which would otherwise be drawn) and only its silhouette, borders and
      sharp creases are drawn, the body itself invisible but still hiding
      the lines behind it (the contour view's lander).
  The two passes share the camera, so a textured frame and its blueprint
  line up exactly, and the saver can fade between them.

THE FILE IT WRITES (little-endian)
  b"LND1", u32 size, u32 frames, then for each frame in heading order:
    size * size * 4 bytes   textured, RGBA, premultiplied by alpha, rows
                            top to bottom
    size * size bytes       blueprint line coverage, 0 to 255, same layout
  The saver also uses the textured frame's alpha as the blueprint's body
  (it darkens the map under the drawing, as ink on a chart would).
"""
import math
import os
import struct
import sys
import tempfile

import bpy
import numpy as np
from mathutils import Vector

# By default one frame: a still image of the lander, facing HEADING (a
# three-quarter view with the hatch side toward the camera).
#
# Or a SWEEP: FRAMES frames spread evenly over SWEEP degrees centred on
# HEADING, which the saver eases through across a flyover, blending each
# screen frame from the two nearest, so the lander turns smoothly, like
# video. The step between frames must stay small for that: at 1 degree the
# lander's edge moves about 3 pixels on screen, and a blend of two such
# views reads as motion. (A full turn in 16 steps of 22.5 degrees was tried
# first: blended, its frames were too far apart and drew a double image;
# stepped, it looked like a cheap sprite. Hence a small sweep.)
#
#   ... -- <out.bin>                 a still, 512 x 512
#   ... -- <out.bin> 16 15           16 frames over 15 degrees, 384 x 384
FRAMES = 1
HEADING = 60.0
SWEEP = 0.0
SIZE = 512
ELEVATION = 55.0

# THE LIVE MODEL (written beside the frames as lander_mesh.bin)
# For a still, the script also exports a simplified copy of the model for
# the saver to draw live in 3D, so the coloured lander can turn smoothly at
# any angle: TRIANGLES triangles, the colour texture at TEXTURE pixels, and
# the exact camera and Sun used for the still, so that at the still's
# heading the live model lands on the still blueprint pixel for pixel. It
# turns from HEADING to HEADING + LIVE_SWEEP and back, so the framing
# leaves room for that whole turn.
TRIANGLES = 80000
TEXTURE = 1024
LIVE_SWEEP = 15.0

args = sys.argv[sys.argv.index("--") + 1:]
out = args[0]
if len(args) > 1:
    FRAMES = int(args[1])
    SWEEP = float(args[2]) if len(args) > 2 else 15.0
    # Several frames at 512 add up (1.3 MB each); a little above the
    # lander's size on screen is enough.
    SIZE = 384
scene = bpy.context.scene
model = next(o for o in scene.objects if o.type == "MESH")

# Centre the model on the origin at its own centre, so it turns in place.
corners = [model.matrix_world @ Vector(c) for c in model.bound_box]
low = Vector([min(c[i] for c in corners) for i in range(3)])
high = Vector([max(c[i] for c in corners) for i in range(3)])
centre = (low + high) / 2
model.location -= centre
# The farthest any part can be from the vertical axis through the centre,
# or from the centre in height: the camera must frame that at every heading.
half_height = (high.z - low.z) / 2
reach = max(Vector((c.x - centre.x, c.y - centre.y)).length for c in corners)

# Turn the lander on a pivot at its centre rather than by its own rotation:
# a model imported from glTF (as Meshy's are) is set to quaternion
# rotation, which ignores `rotation_euler`, and the first try at this
# rendered sixteen identical headings because of it.
pivot = bpy.data.objects.new("Pivot", None)
scene.collection.objects.link(pivot)
bpy.context.view_layer.update()
world_matrix = model.matrix_world.copy()
model.parent = pivot
model.matrix_world = world_matrix

# A low Sun, fixed in the world while the lander turns under it, as it
# would be in flight.
sun_data = bpy.data.lights.new("Sun", "SUN")
sun_data.energy = 4.0
sun_data.angle = math.radians(0.5)
sun = bpy.data.objects.new("Sun", sun_data)
scene.collection.objects.link(sun)
sun.rotation_euler = (math.radians(60), 0, math.radians(35))

world = scene.world or bpy.data.worlds.new("World")
scene.world = world
world.use_nodes = True
background = world.node_tree.nodes.get("Background")
background.inputs[0].default_value = (0.02, 0.024, 0.03, 1.0)
background.inputs[1].default_value = 0.3

# Orthographic camera, looking down at ELEVATION degrees from the south.
camera_data = bpy.data.cameras.new("Camera")
camera_data.type = "ORTHO"
e = math.radians(ELEVATION)
# Height of the framed region: the turning lander's extent seen at this
# elevation (its height foreshortened, plus its reach either way), with a
# margin so legs never touch the frame's edge.
# Seen from ELEVATION degrees, the turning lander's footprint spans 2 x
# reach across, and its height (foreshortened by cos e) plus its footprint
# (by sin e) up the picture; frame the larger, with a 10% margin. (A first
# estimate framed it a third too loosely.)
camera_data.ortho_scale = max(2 * reach, 2 * half_height * math.cos(e) + 2 * reach * math.sin(e)) * 1.1
camera = bpy.data.objects.new("Camera", camera_data)
scene.collection.objects.link(camera)
scene.camera = camera
distance = 10 * (reach + half_height)
camera.location = Vector((0, -math.cos(e), math.sin(e))) * distance
camera.rotation_euler = (math.pi / 2 - e, 0, 0)

scene.render.engine = "BLENDER_EEVEE"
scene.render.resolution_x = scene.render.resolution_y = SIZE
scene.render.film_transparent = True
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGBA"
scene.render.image_settings.color_depth = "8"
# Plain sRGB output: the colours as they are, not a film look.
scene.view_settings.view_transform = "Standard"
scene.view_settings.look = "None"

work = tempfile.mkdtemp(prefix="lander-")

def heading(i):
    """The turn for frame `i`: HEADING for a still; for a sweep, evenly
    from SWEEP/2 before HEADING to SWEEP/2 after it."""
    if FRAMES == 1:
        return math.radians(HEADING)
    return math.radians(HEADING - SWEEP / 2 + SWEEP * i / (FRAMES - 1))

def render_all(prefix):
    paths = []
    for i in range(FRAMES):
        pivot.rotation_euler = (0, 0, heading(i))
        path = os.path.join(work, f"{prefix}-{i:02d}.png")
        scene.render.filepath = path
        bpy.ops.render.render(write_still=True)
        paths.append(path)
    return paths

def pixels(path, size):
    """An 8-bit PNG as rows top to bottom of RGBA floats 0..1, exactly as
    stored (Blender keeps a byte image's values unconverted here)."""
    image = bpy.data.images.load(path)
    data = np.empty(size * size * 4, dtype=np.float32)
    image.pixels.foreach_get(data)
    bpy.data.images.remove(image)
    return data.reshape(size, size, 4)[::-1]

# Frame it tightly: a quick small render of every heading shows where the
# lander actually lands in the picture; then the camera is narrowed and
# shifted so the lander (all headings together) fills FILL of the square.
FILL = 0.92
probe = 192
scene.render.resolution_x = scene.render.resolution_y = probe
covered = np.zeros((probe, probe), dtype=bool)
# Every heading the lander will be seen at: the frames, and for a still,
# the live model's turn as well.
if FRAMES == 1:
    probe_headings = [math.radians(HEADING + LIVE_SWEEP * k / 4) for k in range(5)]
else:
    probe_headings = [heading(i) for i in range(FRAMES)]
for i, h in enumerate(probe_headings):
    pivot.rotation_euler = (0, 0, h)
    path = os.path.join(work, f"probe-{i:02d}.png")
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    covered |= pixels(path, probe)[..., 3] > 0.02
rows, cols = np.nonzero(covered)
left, right, top, bottom = cols.min() / probe, (cols.max() + 1) / probe, rows.min() / probe, (rows.max() + 1) / probe
span = max(right - left, bottom - top)
old_scale = camera_data.ortho_scale
camera_data.ortho_scale = old_scale * span / FILL
# Shift is in units of the (new) frame's width; up the picture is +y.
camera_data.shift_x = ((left + right) / 2 - 0.5) * old_scale / camera_data.ortho_scale
camera_data.shift_y = (0.5 - (top + bottom) / 2) * old_scale / camera_data.ortho_scale
scene.render.resolution_x = scene.render.resolution_y = SIZE
print(f"REPORT framing: the lander spanned {span:.0%} of the first square; now {FILL:.0%}")

textured = render_all("textured")

def export_mesh(path):
    """Write the live model: simplified mesh in world space at the still's
    heading, its colour texture, the camera and the Sun. Layout
    (little-endian):
        b"LNM1", u32 vertices, u32 indices, u32 texture size,
        f32 x 16   camera: world to clip, row-major (OpenGL clip, z -1..1),
                   for the same square picture as the still
        f32 x 3    direction toward the Sun, world space
        f32        the live turn, degrees (about world Z, through the
                   lander's centre, which is the origin)
        vertices   f32 position x 3, normal x 3, texture u, v (v from the
                   top), each
        indices    u32 x 3 a triangle
        texture    RGBA, rows top to bottom, colours as stored (sRGB)
    """
    pivot.rotation_euler = (0, 0, math.radians(HEADING))
    bpy.context.view_layer.update()
    simplify = model.modifiers.new("ForLive", "DECIMATE")
    simplify.ratio = min(1.0, TRIANGLES / max(1, len(model.data.polygons)))
    deps = bpy.context.evaluated_depsgraph_get()
    evaluated = model.evaluated_get(deps)
    mesh = evaluated.to_mesh()
    mesh.calc_loop_triangles()
    world_matrix = model.matrix_world.copy()
    normal_matrix = world_matrix.to_3x3().inverted().transposed()
    uv = mesh.uv_layers.active.data
    corner_normals = mesh.corner_normals
    vertices, index_of, indices = [], {}, []
    for tri in mesh.loop_triangles:
        for loop in tri.loops:
            v = mesh.loops[loop].vertex_index
            n = (normal_matrix @ corner_normals[loop].vector).normalized()
            t = uv[loop].uv
            key = (v, round(t.x, 5), round(t.y, 5), round(n.x, 2), round(n.y, 2), round(n.z, 2))
            i = index_of.get(key)
            if i is None:
                p = world_matrix @ mesh.vertices[v].co
                i = len(vertices)
                index_of[key] = i
                vertices.append((p.x, p.y, p.z, n.x, n.y, n.z, t.x, 1.0 - t.y))
            indices.append(i)
    evaluated.to_mesh_clear()
    model.modifiers.remove(simplify)

    # The colour texture: whatever feeds the material's Base Color.
    image = None
    for slot in model.material_slots:
        tree = slot.material.node_tree if slot.material and slot.material.use_nodes else None
        if not tree:
            continue
        for node in tree.nodes:
            if node.type == "BSDF_PRINCIPLED" and node.inputs["Base Color"].is_linked:
                source = node.inputs["Base Color"].links[0].from_node
                if source.type == "TEX_IMAGE":
                    image = source.image
    if image is None:
        raise RuntimeError("no colour texture found on the model")
    small = image.copy()
    small.scale(TEXTURE, TEXTURE)
    texels = np.empty(TEXTURE * TEXTURE * 4, dtype=np.float32)
    small.pixels.foreach_get(texels)
    bpy.data.images.remove(small)
    texels = texels.reshape(TEXTURE, TEXTURE, 4)[::-1]
    texels[..., 3] = 1.0

    deps = bpy.context.evaluated_depsgraph_get()
    clip = camera.calc_matrix_camera(deps, x=SIZE, y=SIZE) @ camera.matrix_world.inverted()
    toward_sun = (sun.matrix_world.to_3x3() @ Vector((0, 0, 1))).normalized()

    with open(path, "wb") as f:
        f.write(b"LNM1")
        f.write(struct.pack("<III", len(vertices), len(indices), TEXTURE))
        f.write(struct.pack("<16f", *[clip[r][c] for r in range(4) for c in range(4)]))
        f.write(struct.pack("<3f", *toward_sun))
        f.write(struct.pack("<f", LIVE_SWEEP))
        f.write(np.asarray(vertices, dtype=np.float32).tobytes())
        f.write(np.asarray(indices, dtype=np.uint32).tobytes())
        f.write(np.clip(np.round(texels * 255), 0, 255).astype(np.uint8).tobytes())
    print(f"REPORT wrote {path}: {len(vertices):,} vertices, {len(indices) // 3:,} triangles, "
          f"{TEXTURE}x{TEXTURE} texture, {os.path.getsize(path):,} bytes")

if FRAMES == 1:
    export_mesh(os.path.join(os.path.dirname(os.path.abspath(out)), "lander_mesh.bin"))

# The blueprint pass: simplified mesh, invisible body that still hides
# lines behind it ("holdout"), Freestyle lines only.
decimate = model.modifiers.new("Simplify", "DECIMATE")
decimate.ratio = min(1.0, 40000 / max(1, len(model.data.polygons)))
holdout = bpy.data.materials.new("Holdout")
holdout.use_nodes = True
nodes = holdout.node_tree.nodes
nodes.clear()
hold = nodes.new("ShaderNodeHoldout")
output = nodes.new("ShaderNodeOutputMaterial")
holdout.node_tree.links.new(hold.outputs[0], output.inputs["Surface"])
model.data.materials.clear()
model.data.materials.append(holdout)
sun_data.energy = 0.0
background.inputs[1].default_value = 0.0

scene.render.use_freestyle = True
scene.render.line_thickness_mode = "ABSOLUTE"
scene.render.line_thickness = 1.0
settings = bpy.context.view_layer.freestyle_settings
settings.crease_angle = math.radians(130)
lineset = settings.linesets[0] if settings.linesets else settings.linesets.new("Lines")
lineset.select_by_visibility = True
lineset.visibility = "VISIBLE"
lineset.select_by_edge_types = True
lineset.select_silhouette = True
lineset.select_border = True
lineset.select_crease = True
style = lineset.linestyle or bpy.data.linestyles.new("Lines")
lineset.linestyle = style
style.color = (1.0, 1.0, 1.0)
style.thickness = 1.0

lines = render_all("lines")

with open(out, "wb") as f:
    f.write(b"LND1")
    f.write(struct.pack("<II", SIZE, FRAMES))
    coverage_total = 0.0
    for t_path, l_path in zip(textured, lines):
        t = pixels(t_path, SIZE)
        rgb = t[..., :3] * t[..., 3:4]  # premultiply
        rgba = np.concatenate([rgb, t[..., 3:4]], axis=2)
        f.write(np.clip(np.round(rgba * 255), 0, 255).astype(np.uint8).tobytes())
        l = pixels(l_path, SIZE)
        # A line's coverage: its alpha, times how white it is (the body is
        # invisible, so only the strokes have any).
        cover = l[..., 3] * l[..., :3].max(axis=2)
        coverage_total += float(cover.mean())
        f.write(np.clip(np.round(cover * 255), 0, 255).astype(np.uint8).tobytes())

opaque = float((pixels(textured[0], SIZE)[..., 3] > 0.5).mean())
print(f"REPORT wrote {out}: {FRAMES} frames of {SIZE}x{SIZE}, {os.path.getsize(out):,} bytes")
print(f"REPORT frame 0: lander covers {opaque:.1%} of its square; mean line coverage {coverage_total / FRAMES:.3f}")
print(f"REPORT working pictures in {work}")
