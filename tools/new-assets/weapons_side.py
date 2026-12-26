# Pictures of the weapons from their side, for the menus and to compare them with a drawing: read by
# weapons_blender.py.

LOOKS = {"blued": (0.030, 0.033, 0.040, 1, 0.30), "black": (0.012, 0.012, 0.013, 0.2, 0.42), "steel": (0.42, 0.42, 0.41, 1, 0.28), "stainless": (0.50, 0.50, 0.49, 1, 0.27), "brass": (0.62, 0.40, 0.14, 1, 0.28), "iron": (0.10, 0.10, 0.10, 1, 0.42), "red": (0.45, 0.02, 0.02, 0, 0.4), "white": (0.7, 0.7, 0.62, 0, 0.5), "string": (0.03, 0.03, 0.027, 0, 0.7), "lead": (0.2, 0.2, 0.2, 1, 0.5), "hole": (0.002, 0.002, 0.002, 0, 0.9), "glass": (0.01, 0.02, 0.03, 0, 0.05), "rubber": (0.015, 0.015, 0.015, 0, 0.7), "glow red": (0.9, 0.05, 0.02, 0, 0.4), "glow green": (0.1, 0.85, 0.08, 0, 0.4), "yellow": (0.85, 0.62, 0.02, 0, 0.4), "knurled": (0.018, 0.018, 0.019, 0.3, 0.5), "synthetic": (0.017, 0.017, 0.018, 0, 0.55), "carbon": (0.015, 0.015, 0.017, 0, 0.35), "bone": (0.5, 0.42, 0.28, 0, 0.35)}
WOODS = {"walnut": ((0.030, 0.010, 0.004), (0.20, 0.070, 0.024)), "checkered": ((0.022, 0.008, 0.003), (0.13, 0.045, 0.016)), "maple": ((0.22, 0.10, 0.035), (0.46, 0.25, 0.10)), "horn": ((0.02, 0.008, 0.004), (0.10, 0.04, 0.016)), "curly maple": ((0.055, 0.013, 0.004), (0.26, 0.080, 0.022)), "fruitwood": ((0.11, 0.035, 0.010), (0.34, 0.14, 0.045))}
# How the strings run: from the nock to both ends, and where the arrow lies.
STRUNG = {"recurve": {"string up": ((0.0085, 0.2565, -0.032), (0, 0.248, 0.690)), "string down": ((0.0085, 0.2565, -0.032), (0, 0.250, -0.755))}, "compound": {"string up": ((0.0085, 0.2037, -0.032), (0, 0.2037, 0.352)), "string down": ((0.0085, 0.2037, -0.032), (0, 0.2037, -0.424))}, "crossbow": {"string left": ((0, -0.315, 0.0270), (0.222, -0.317, 0.0160)), "string right": ((0, -0.315, 0.0270), (-0.222, -0.317, 0.0160))}}


def paint():
    for n in STUFF:
        m = stuff(n)
        m.use_nodes = True
        t = m.node_tree
        p = t.nodes["Principled BSDF"]
        new, link = t.nodes.new, t.links.new
        place = new("ShaderNodeTexCoord")
        if n in WOODS or n in ("camo", "sleeve", "glove"):
            p.inputs["Roughness"].default_value = 0.36 if n in WOODS else 0.6
            ramp = new("ShaderNodeValToRGB")
            scale = new("ShaderNodeMapping")
            noise = new("ShaderNodeTexNoise")
            link(place.outputs["Object"], scale.inputs["Vector"])
            link(scale.outputs["Vector"], noise.inputs["Vector"])
            link(noise.outputs["Fac"], ramp.inputs["Fac"])
            link(ramp.outputs["Color"], p.inputs["Base Color"])
            if n in WOODS:
                scale.inputs["Scale"].default_value = (90, 7, 130)
                if n == "curly maple":
                    scale.inputs["Scale"].default_value = (40, 95, 14)
                noise.inputs["Detail"].default_value, noise.inputs["Distortion"].default_value = 5, 0.8
                a, b = WOODS[n]
                ramp.color_ramp.elements[0].color, ramp.color_ramp.elements[1].color = (*a, 1), (*b, 1)
                ramp.color_ramp.elements[0].position, ramp.color_ramp.elements[1].position = 0.32, 0.70
                if n == "checkered":
                    wave = [new("ShaderNodeTexWave") for _ in range(2)]
                    bump = new("ShaderNodeBump")
                    low = new("ShaderNodeMath")
                    low.operation = "MINIMUM"
                    for k, o in enumerate(wave):
                        turn = new("ShaderNodeMapping")
                        turn.inputs["Rotation"].default_value = (math.radians(35 if k else -35), 0, 0)
                        link(place.outputs["Object"], turn.inputs["Vector"])
                        link(turn.outputs["Vector"], o.inputs["Vector"])
                        o.bands_direction = "Y"
                        o.inputs["Scale"].default_value = 150
                        link(o.outputs["Fac"], low.inputs[k])
                    link(low.outputs[0], bump.inputs["Height"])
                    bump.inputs["Distance"].default_value = 0.0012
                    link(bump.outputs["Normal"], p.inputs["Normal"])
            else:
                scale.inputs["Scale"].default_value = (26, 26, 26)
                noise.inputs["Detail"].default_value, noise.inputs["Distortion"].default_value = 3, 1.6
                e = ramp.color_ramp.elements
                ramp.color_ramp.interpolation = "CONSTANT"
                e[0].color, e[0].position = (0.012, 0.012, 0.008, 1), 0
                e[1].color, e[1].position = (0.055, 0.050, 0.026, 1), 0.42
                for at_, c in ((0.50, (0.16, 0.13, 0.075)), (0.57, (0.035, 0.045, 0.018)), (0.63, (0.24, 0.20, 0.13)), (0.69, (0.07, 0.04, 0.02))):
                    e.new(at_).color = (*c, 1)
        else:
            r, g, b, metal, rough = LOOKS.get(n, (0.5, 0.3, 0.1, 0, 0.5))
            p.inputs["Base Color"].default_value = (r, g, b, 1)
            p.inputs["Metallic"].default_value, p.inputs["Roughness"].default_value = metal, rough


def side_view(name, w, wide):
    """OUT/NAME.png with nothing behind it. Guns point to the right, bows are seen from their left."""
    if not scene.get("painted"):
        scene["painted"] = 1
        paint()
        scene.render.engine = "CYCLES"
        scene.cycles.samples, scene.cycles.use_denoising = 48, True
        scene.render.film_transparent = True
        scene.render.image_settings.file_format, scene.render.image_settings.color_mode = "PNG", "RGBA"
        scene.view_settings.view_transform = "AgX"
        scene.view_settings.exposure = -0.2
        world = bpy.data.worlds.new("w")
        world.use_nodes = True
        world.node_tree.nodes["Background"].inputs[0].default_value = (0.75, 0.80, 0.88, 1)
        world.node_tree.nodes["Background"].inputs[1].default_value = 0.55
        scene.world = world
        scene.camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
        scene.camera.data.type = "ORTHO"
        scene.collection.objects.link(scene.camera)
        for x, turn, power, size in ((1, (62, 0, 0), 4.0, 0.25), (1, (118, 0, 25), 0.8, 0.8), (1, (15, 0, -30), 2.0, 0.4)):
            for side in (1, -1):
                l = bpy.data.objects.new(f"light {side}", bpy.data.lights.new("l", "SUN"))
                l.data.energy, l.data.angle = power, size
                l.rotation_euler = Euler((math.radians(turn[0]), 0, math.radians(90 * side + turn[2])))
                scene.collection.objects.link(l)
    bow = name in ("recurve", "compound")
    for l in scene.objects:
        if l.name.startswith("light"):
            l.hide_render = l.name.startswith("light 1") != bow
    shown = [o for group, parts in w.items() if group not in w.loose for o in parts]
    for group, (a, b) in STRUNG.get(name, {}).items():
        a, b = Vector(a), Vector(b)
        for o in w[group]:
            way = b - a
            o.data.transform(Matrix.Translation(a) @ way.to_track_quat("Y", "Z").to_matrix().to_4x4() @ Matrix.Diagonal((1, way.length, 1, 1)))
            shown.append(o)
    if name == "flintlock":
        shown += moved(w["rod"], (0, -0.204, -0.0161))
    for o in shown:
        scene.collection.objects.link(o)
    points = np.concatenate([np.array([v.co for v in o.data.vertices]) for o in shown])
    low, high = points.min(0), points.max(0)
    mid, size = (low + high) / 2, high - low
    cam = scene.camera
    cam.location = (3 if bow else -3, mid[1], mid[2])
    cam.rotation_euler = Euler((math.pi / 2, 0, math.pi / 2 if bow else -math.pi / 2))
    long, tall = size[1] * 1.02, size[2] * 1.03
    scene.render.resolution_x, scene.render.resolution_y = (wide, max(1, round(wide * tall / long))) if long > tall else (max(1, round(wide * long / tall)), wide)
    cam.data.ortho_scale = max(long, tall)
    scene.render.filepath = str(OUT / f"{name}.png")
    bpy.ops.render.render(write_still=True)
    if name == "crossbow":
        cam.location, cam.rotation_euler = (mid[0], mid[1], 3), Euler((0, 0, -math.pi / 2))
        scene.render.resolution_y = round(wide * size[0] / long * 1.02)
        scene.render.filepath = str(OUT / f"{name} top.png")
        bpy.ops.render.render(write_still=True)
        # For the menus: from the right, above and in front, so that its bow shows.
        turn = Euler((math.radians(52), 0, math.radians(-62)))
        back = turn.to_matrix().inverted()
        seen = np.array([back @ Vector(v) for v in points])
        low, high = seen.min(0), seen.max(0)
        cam.location = turn.to_matrix() @ Vector(((low[0] + high[0]) / 2, (low[1] + high[1]) / 2, high[2] + 1))
        cam.rotation_euler = turn
        across, up = (high - low)[:2] * 1.02
        scene.render.resolution_y = round(wide * up / across)
        cam.data.ortho_scale = max(across, up)
        scene.render.filepath = str(OUT / f"{name} menu.png")
        bpy.ops.render.render(write_still=True)
    for o in shown:
        scene.collection.objects.unlink(o)
    print("## picture", name, [round(float(v), 3) for v in size])
