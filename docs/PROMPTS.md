# The prompts

Every prompt here is copied from the project's own records by a script, letter for letter, spelling mistakes
included. Nothing was tidied up or written afterwards. Where a prompt isn't known, it says so. The story around
them is in [MAKING-OF.md](MAKING-OF.md).

1. [What Claude was asked](#1-what-claude-was-asked)
2. [Pictures of the forests, made with Gemini](#2-pictures-of-the-forests-made-with-gemini)
3. [Weapons and the truck](#3-weapons-and-the-truck)
4. [Pictures of the menus](#4-pictures-of-the-menus)
5. [Sounds](#5-sounds)
6. [The guide's voice](#6-the-guides-voice)
7. [What isn't here](#7-what-isnt-here)

## 1. What Claude was asked

The code, the maps, the 3D models and the tests were made by Claude in Claude Code. There was no long master
prompt. These are the messages that steered the project, in their order. Times are New York time.

**Dec 24, 8:59 PM**

> ...\Deer_Hunter_II_The_Hunt_Continues_Win_ISO_EN Lets do a similar thing as we did with deer hunter 1, currently the game seems to crash on when starting or something

**Dec 24, 9:09 PM**

> If you get the fix working, create a github and start with the fix as the first version

**Dec 24, 9:10 PM**

> plan is to rebuild in rust, and then update with modern graphics

**Dec 24, 10:23 PM**

> swarm the project until 11pm

**Dec 24, 10:27 PM**

> why do i hear the deer hunter 1 gun sound sometimes?

**Dec 25, 7:30 AM**

> We have the deer model from deer hunter one you can use for the deer

**Dec 25, 8:27 AM**

> the deer is messed up notw

**Dec 25, 8:28 AM**

> was floating, animations were strecthing model

**Dec 25, 8:40 AM**

> I yes, i dont even want you to ask to continue. continue unless i tell you to stop :-)

**Dec 25, 8:43 AM**

> I'm going to want to implement modern WASD and camera controls.

**Dec 25, 9:01 AM**

> it should work like deer hunter 1, where it uses their copy to pull assets i believe; idk how you made it really.

**Dec 25, 9:03 AM**

> were going to be replacing the assets with new ones, but it should let them use the original version if they want

**Dec 25, 9:08 AM**

> sure, use the male voice we used in deer hunter 1

**Dec 25, 9:10 AM**

> in the mod pack version, lets add a settings button to the main menu that looks like it belongs there instead of an overlay

**Dec 25, 11:07 AM**

> i had gemini create this mockup of the modded version look we should go for

**Dec 25, 11:09 AM**

> the snow in the new mod should be effected by footprints, and mud should as well, etc.

**Dec 25, 11:30 AM**

> the menu comes onto screen partly into the frame instead of at the edge of the screen. as it scrolls onto the screen it shouldn't be noticable its only partly there

**Dec 25, 12:05 PM**

> The main menu art you made looks great. the original has the companys logo on the left side and panes to the right. should put a logo somewhere on the left like the original. is there a way to make the fireplace flames animated without degrading the beatiful art?

**Dec 25, 12:05 PM**

> i don't want to put my logo, i wanted to pay hommage to the original

**Dec 25, 12:14 PM**

> add a controls tab to the settings where you can change keybindings, that way we can remove the text off the screen that says what they are

**Dec 25, 12:17 PM**

> the windshield art is messed up, the stripe goes across the wheelwells, there are no wheelwell back wall, you can see through the bed of the truck

**Dec 25, 12:54 PM**

> the rifle needs held more like the mockup with the arm angles and such

**Dec 25, 1:06 PM**

> slug shotgun doesn't match the art, the model in game is wood. the muzzle loader has the hand in the way of the sights. make the scope on the gun not be a solid shape and have see through sights as you bring it up and lower it

**Dec 25, 1:14 PM**

> have the gun reloads for the rifle and shotguns load in the currect amount of missing shells

**Dec 25, 1:42 PM**

> It would need to be an independent judge or the quality/ closeness to the mockup, and ask the session for fixs. we can try it on sometime sometime you feel its worth testing

**Dec 25, 2:05 PM**

> do you think having the judge provide marked up images as feedback along with text for provide a meaningful benefit?

**Dec 25, 8:04 PM**

> The barns and stuff you made look great, if would be neat if they were enterable.

**Dec 25, 8:37 PM**

> I can't tell much difference from what you already made

**Dec 25, 8:38 PM**

> That's much better

**Dec 25, 10:45 PM**

> I'm about to go to bed. What could you work on adding it improving overnight?

**Dec 25, 10:45 PM**

> You didn't need to keep prs just merge everything

**Dec 25, 10:49 PM**

> Work on everything that needs done to bring the game to or past parity with the original. Maybe add some critter wildlife to the world. Squirrels climbing trees type of things that add life to the forest.

**Dec 26, 7:24 AM**

> Are there more forests we can do? If wasv that the did types

**Dec 26, 7:25 AM**

> The new ones sound good. Let's get so the original ones done first then do that

**Dec 26, 9:05 AM**

> the ammo boxes on the target range are two plain, need better textures. The truck is to low poly, it has issues around the headlights, and some layer fighting in the bed wheel wells.

**Dec 26, 9:07 AM**

> have the truck, and trees, etc show bullet holes

**Dec 26, 10:07 AM**

> Just make sure it's in the correct location on the map

**Dec 26, 10:12 AM**

> Once all those are done package it for GitHub with screenshots and a guide explaining how we made the mod, prompts used to generate assets, etc documentary style.

**Dec 26, 10:14 AM**

> It isn't it's own game, it is a mod you have to use the original game with like how we did with deer hunter 1. Have the release installer work the same way.

After version 2.0 was out:

**Dec 26, 2:27 PM**

> tree texture is to repetitive. the walking in water sound sounds like a hammer hitting a table. The map is terrain all looks the same with no hills, gullies, etc. Are the deer location supposed to show on the map by default? When you make waypoints on the map have them show up on the navigation bar

**Dec 26, 2:30 PM**

> have the waypoints only show up on the navigation bar if you have the gps with you.

**Dec 26, 2:30 PM**

> the game is still missing a splashscreen image, currently it is a white square

**Dec 26, 6:06 PM**

> Looks better. The water sounds are right. Olny thing i see is that these trees end at a stump looking thing at the top which i don't think is natural?

**Dec 26, 6:07 PM**

> Can you make the tires on the truck deflate if you shoot them, and the glass in the headlights, taillights, and windows as a sort of easter egg

**Dec 26, 6:50 PM**

> The truck destruction looks and works good. There is layer fighting on the side mirrors, and make them destroyable as well.

(In the first and one later message, the start of a folder's path was cut off.)

## 2. Pictures of the forests, made with Gemini

Claude wrote these prompts, and the project's owner ran them in Google Gemini and sent the pictures back. The game
was then built towards them.

### Michigan

The first try, together with a screenshot of the game. It asked to keep everything where it was, and the answer to the
result was "I can't tell much difference from what you already made":

```text
Turn this game screenshot into a photorealistic view of a northern Michigan forest in October. Keep exactly the same viewpoint, the same place and size of every large tree, the same ground and horizon, and the same 16:9 shape. Trees: paper birches with white peeling bark and airy golden leaves, sugar and red maples in red and orange, a few red oaks, young maples, and white pines in the distance. Crowns should be loose, with fine leaves, visible branches and sky showing through. Ground: a deep layer of fallen maple, birch and oak leaves in natural size, dry golden grass that blends into it, bracken fern turned brown, low bushes, twigs, and a few mossy stones. Low warm sun, soft shadows, light mist between the far trees. No people, animals, weapons, text or interface.
```

The second try, with the same screenshot. "That's much better":

```text
Use this game screenshot only as a rough guide for the place and the camera height. Create a photograph of a real, dense northern Michigan forest in October, as a deer hunter would see it. You may move, add and replace trees. Mix of old and young sugar maples, red maples, paper birches, red oaks and white pines, with thick undergrowth, fallen logs, ferns, saplings and a deep layer of natural-size fallen leaves. A faint deer trail leads into the trees. Low golden morning sun through the branches, light mist, rich but natural colors. 16:9. No people, animals, weapons, text or interface.
```

### Georgia

The first prompt:

```text
Turn this game screenshot into a photorealistic view of a longleaf pine forest in southern Georgia in late autumn. Keep exactly the same viewpoint, the same place and size of every large tree, the same slope and horizon, and the same 16:9 shape. Trees: tall longleaf pines with orange-brown plated bark and round tufts of very long needles at the branch ends, southern red oaks and turkey oaks with rust-red leaves, and young longleaf pines like green bottle brushes. Ground: a thick layer of brown pine needles, pine cones, clumps of wiregrass in green and straw yellow, saw palmetto, low gallberry bushes, and fallen twigs. Clear morning light, soft long shadows, thin mist in the distance. No people, animals, weapons, text or interface.
```

And the one that was used:

```text
Use this game screenshot only as a rough guide for the place and the camera height. Create a photograph of a real longleaf pine forest in southern Georgia in late autumn, as a deer hunter would see it. You may move, add and replace trees. Tall longleaf pines of different ages with plated orange-brown bark and tufts of very long needles, young longleaf pines like green bottle brushes, turkey oaks and southern red oaks with rust-red leaves. Thick undergrowth of wiregrass, saw palmetto and gallberry, with pine cones, fallen branches and a deep layer of brown pine needles. A faint sandy deer trail leads into the trees. Clear low morning sun, long soft shadows, thin mist, natural colors. 16:9. No people, animals, weapons, text or interface.
```

### Bark, moss and leaves

Cut out and used on the trees and the ground of the game:

```text
Create a reference sheet of separate, photorealistic natural materials on a pure white background, evenly lit with soft, shadow-free light, sharp focus, no text or labels, none overlapping, 16:9. Include: a flat section of paper birch bark, a flat section of mature sugar maple bark, a flat section of red oak bark, a flat section of white pine bark, a patch of green moss, grey-green lichen on bark, a broken mossy log end, a weathered grey stone with moss, and a square patch of forest floor covered with small fallen autumn leaves seen straight from above.
```

### Pennsylvania

With a screenshot of the game:

```text
Turn this game screenshot into a photorealistic view of a Pennsylvania hardwood forest in late autumn, just after the first thin snow. Keep the eye-level view, but feel free to change the trees and ground. Tall bare oaks, smooth grey beeches still holding a few pale tan leaves, some black birches, and dark green hemlocks along a small rocky creek. Patchy snow with brown oak leaves showing through, mossy stones, fallen logs, a faint deer trail. Soft, cold morning light. No people, animals, weapons, text or interface. 16:9.
```

### Washington

With a screenshot of the game:

```text
Turn this game screenshot into a photorealistic view of an old-growth mountain forest in Washington's Cascades in deep winter. Keep the eye-level view, but feel free to change the trees and ground. Giant Douglas firs and western red cedars with thick, furrowed trunks, moss and lichen hanging from the branches, and heavy snow on the boughs. Deep snow with sword ferns poking through, huge snow-covered fallen logs, a few bare alders, a steep slope and low mist between the trunks. No people, animals, weapons, text or interface. 16:9.
```

### Louisiana

**The swamp** (two or three different views would be great)

```text
Photorealistic eye-level view of a Louisiana cypress swamp in late autumn, early morning. Huge bald cypresses with wide flared bases and rust-orange needles, water tupelos, long grey Spanish moss, cypress knees rising from still, dark water with patches of duckweed. A low ridge of dry, leaf-covered ground with a deer trail, dwarf palmettos and live oaks, so a hunter could walk through. Light mist, soft golden light between the trunks. No people, animals, weapons, text or interface. 16:9.
```

**A place to find**

```text
Photorealistic eye-level view of an old, abandoned fishing shack on wooden stilts at the edge of a Louisiana cypress swamp in late autumn. Weathered grey boards, rusty tin roof, a porch over the water, open windows, a plank walkway leading to it from dry ground, a half-sunken wooden boat beside it. Bald cypresses with Spanish moss, dark still water, light mist. No people, animals, weapons, text or interface. 16:9.
```

**Plant sheet**

```text
Reference sheet of separate, photorealistic natural items on a pure white background, evenly lit, no shadows, sharp focus, no text, none overlapping, portrait format. Include: a bald cypress branch with rust-orange needles, a green cypress branch, hanging Spanish moss, a live oak branch with leaves, a water tupelo branch, a dwarf palmetto, a single palmetto leaf, swamp grass, a fern, cypress knees, a patch of duckweed, fallen cypress needles and brown leaves, a mossy broken log, a flat section of cypress bark.
```

### Texas

**The brush country** (two or three different views)

```text
Photorealistic eye-level view of South Texas brush country in late autumn, early morning. Honey mesquite trees, prickly pear cactus, thorny blackbrush and huisache, a few live oaks, tall golden grass, pale sandy soil with a narrow deer trail and a dry creek bed. Gently rolling land with a long view, warm low sunlight, big sky. No people, animals, weapons, text or interface. 16:9.
```

**A place to find**

```text
Photorealistic eye-level view of an abandoned ranch in South Texas brush country in late autumn: an old wooden windmill tower with a rusty metal wheel, a round stone water tank, and a small weathered line shack with a tin roof, open door and open windows, beside a broken cedar-post fence. Mesquite, prickly pear and golden grass around it, warm low sunlight. No people, animals, weapons, text or interface. 16:9.
```

**Plant sheet**

```text
Reference sheet of separate, photorealistic natural items on a pure white background, evenly lit, no shadows, sharp focus, no text, none overlapping, portrait format. Include: a honey mesquite branch with leaves, a mesquite branch with seed pods, a bare thorny branch, a live oak branch, a whole prickly pear cactus, a single prickly pear pad, a blackbrush branch, a yucca, a clump of golden bluestem grass, a clump of short dry grass, a dry weed stalk, a cedar branch, pale sandstone rocks, a flat section of mesquite bark, a square patch of dry sandy ground seen from above.
```

### Oregon

**The rainforest** (two or three different views)

```text
Photorealistic eye-level view of a temperate rainforest on the Pacific Northwest coast in autumn, light rain and drifting fog. Giant Sitka spruces and western hemlocks, bigleaf maples covered in thick hanging moss with some yellow leaves, dense sword ferns, a carpet of moss and clover, a huge nurse log with seedlings growing on it, a narrow muddy deer trail, a clear shallow stream over dark stones. Wet leaves, soft grey-green light, no snow. No people, animals, weapons, text or interface. 16:9.
```

**A place to find**

```text
Photorealistic eye-level view of an abandoned logging camp in a Pacific Northwest rainforest in autumn: a small moss-covered bunkhouse with a sagging shingle roof, open door and open windows, a rusty old steam donkey engine beside it, and a mossy wooden railway trestle crossing a stream. Giant spruces, sword ferns, light rain and fog, no snow. No people, animals, weapons, text or interface. 16:9.
```

**Plant sheet**

```text
Reference sheet of separate, photorealistic natural items on a pure white background, evenly lit, no shadows, sharp focus, no text, none overlapping, portrait format. Include: a Sitka spruce branch, a western hemlock branch, a bigleaf maple branch with green leaves, a single yellow bigleaf maple leaf, hanging club moss, a whole sword fern, a single sword fern frond, a deer fern, a vine maple branch with red leaves, a salal branch, a huckleberry branch, a patch of clover-like oxalis, a mossy log with small seedlings, a square patch of thick green moss, a flat section of Sitka spruce bark.
```

### The picture at the start

For version 2.1. The title was added afterwards by a program:

```text
Photorealistic, cinematic splash screen art for a deer hunting game. A majestic whitetail buck with a large, symmetrical ten-point rack stands alert on a low mossy rise, slightly right of center, looking toward the viewer, breath visible in the cold air. Misty autumn hardwood forest at sunrise, golden light rays between tall trunks, orange and red leaves, a small creek with wet stones in the foreground. In the far distance, blurred and small, a hunter in camouflage beside a tree. The upper left third is calm, darker misty forest, left empty for a title. Rich natural colors, sharp detail on the buck, soft background. No text, no logo, no watermark, no border. 16:9, highest resolution.
```

## 3. Weapons and the truck

Gemini also wrote briefs for Claude, each with a drawing of the thing from all sides. Claude didn't follow them to
the letter: it took sizes, parts and movements from them, and built the models with its own Blender scripts, which
are in [tools/new-assets](../tools/new-assets).

<details>
<summary>.30-06 bolt-action rifle, as sent</summary>

```markdown
I had gemini make this, if its helpful

Using the attached orthographic turnaround sheet as reference, write a self-contained Blender Python (`bpy`) script that procedurally builds this .30-06 wood-stock bolt-action hunting rifle as a clean, animatable in-game asset, rigs it with named pivot empties, authors keyframed animations, and includes an optional render step to export transparent-background PNG sprite sheets.

### 1. Real-World Dimensions & Coordinate System
- Orientation: +Y forward (muzzle), +Z up, +X right (Blender standard)
- Overall length: ~1.12 m (112 cm)
- Barrel length: ~0.61 m (61 cm), tapered cylindrical profile (2.2 cm at receiver → 1.5 cm at muzzle)
- Stock length: ~0.82 m (82 cm), walnut wood with Monte Carlo cheek rest, pistol grip curve, checkering panels, and matte black rubber recoil pad
- Receiver: ~0.20 m long, cylindrical blued steel with right-side ejection port cutout
- Scope: ~0.34 m long matte-black aluminum body, 40 mm objective bell, 32 mm ocular bell, mounted on two scope rings ~0.12 m apart, elevated ~0.045 m above receiver centerline
- Turrets: windage (right) and elevation (top) cylindrical caps, slightly knurled

### 2. Scene Hierarchy & Named Pivots (Critical for Animation)
Parent everything under `rifle_root` at the grip/trigger pivot point so ADS and recoil feel natural:
- `rifle_root` (Empty, origin at shooter's grip center)
  - `stock_wood` (walnut stock + forend + rubber buttpad + sling swivel studs)
  - `receiver_steel` (receiver body + ejection port + rear tang)
  - `barrel_tapered` (barrel + front ramp sight blade + rear notch sight)
  - `trigger_guard` (metal guard + curved `trigger` child)
  - `bolt_assembly` (Empty, origin on receiver bore centerline so it rotates cleanly around local Y and slides backward along local -Y)
    - `bolt_body` (cylindrical polished steel bolt)
    - `bolt_handle` (swept-back right-side handle + round knob)
  - `magazine_floorplate` (bottom hinged plate, or detachable box mag if desired)
  - `scope_assembly` (Empty)
    - `scope_rings` (front & rear rings + rail base)
    - `scope_body` (tubes + flared objective/ocular bells)
    - `turret_top`, `turret_side`
    - `lens_front`, `lens_rear` (dark glossy tinted glass shader)

### 3. Materials (Procedural PBR)
- **Walnut Wood (`mat_walnut`)**: Warm rich brown procedural wood grain (`Noise` + `Wave` stretched along Y), satin clearcoat (`Roughness ~0.35`, `Specular ~0.5`).
- **Blued Steel (`mat_blued_steel`)**: Dark charcoal-blue metallic (`Metallic 1.0`, `Roughness 0.28–0.35`).
- **Matte Scope Aluminum (`mat_scope_black`)**: Deep anodized matte black (`Metallic 0.85`, `Roughness 0.42`).
- **Polished Bolt Steel (`mat_bolt_chrome`)**: Bright bare steel (`Metallic 1.0`, `Roughness 0.18`).
- **Rubber Buttpad (`mat_rubber`)**: Flat dark gray/black (`Metallic 0.0`, `Roughness 0.85`).
- **Scope Glass (`mat_lens`)**: Low-roughness dark blue-green reflective tint.

### 4. Keyframed Actions (24 fps)
Create separate Blender Actions using the named pivots:
1. `Idle` (1–48): subtle breathing sway on `rifle_root`.
2. `Aim_ADS` (1–12): smooth transition bringing `lens_rear` to camera optical axis.
3. `Fire_Recoil` (1–16): sharp backward kick (-Y) and upward muzzle pitch (+X rotation) on `rifle_root`, returning to resting pose.
4. `Bolt_Cycle` (1–24): `bolt_assembly` rotates up (~60° around local Y), slides back (-0.09 m along Y), slides forward, and rotates back down.
5. `Reload` (1–48): rifle tilts slightly left, `bolt_assembly` locks open, slight hand/mag drop dip on `magazine_floorplate` (or `rifle_root` bob), bolt closes.

### 5. Export & Sprite Rendering Block
At the bottom of the script, include clean toggleable functions:
- `export_glb(filepath)` — exports the rigged mesh + all actions to `.glb`/`.gltf`.
- `render_sprite_frames(action_name, camera_preset, out_dir, res=(1024, 576))` — switches to transparent film (`scene.render.film_transparent = True`), PNG RGBA output, and renders every frame of the specified action from either a `first_person` or `side_profile` camera preset.

Ensure the script runs cleanly in Blender 4.x without external asset dependencies or deprecated `Principled BSDF` socket names.
```

</details>

<details>
<summary>The master prompt from the weapon pack</summary>

````markdown
# Ready-to-Paste Prompt for Claude (.30-06 Bolt-Action Rifle)

Attach `turnarounds/01_bolt_action_30_06_turnaround.png` in Claude and paste this prompt:

```text
Using the attached orthographic turnaround sheet as reference, write a self-contained Blender Python (`bpy`) script that procedurally builds this .30-06 wood-stock bolt-action hunting rifle as a clean, animatable in-game asset, rigs it with named pivot empties, authors keyframed animations, and includes an optional render step to export transparent-background PNG sprite sheets.

### 1. Real-World Dimensions & Coordinate System
- Orientation: +Y forward (muzzle), +Z up, +X right (Blender standard)
- Overall length: ~1.12 m (112 cm)
- Barrel length: ~0.61 m (61 cm), tapered cylindrical profile (2.2 cm at receiver → 1.5 cm at muzzle)
- Stock length: ~0.82 m (82 cm), walnut wood with Monte Carlo cheek rest, pistol grip curve, checkering panels, and matte black rubber recoil pad
- Receiver: ~0.20 m long, cylindrical blued steel with right-side ejection port cutout
- Scope: ~0.34 m long matte-black aluminum body, 40 mm objective bell, 32 mm ocular bell, mounted on two scope rings ~0.12 m apart, elevated ~0.045 m above receiver centerline
- Turrets: windage (right) and elevation (top) cylindrical caps, slightly knurled

### 2. Scene Hierarchy & Named Pivots (Critical for Animation)
Parent everything under `rifle_root` at the grip/trigger pivot point so ADS and recoil feel natural:
- `rifle_root` (Empty, origin at shooter's grip center)
  - `stock_wood` (walnut stock + forend + rubber buttpad + sling swivel studs)
  - `receiver_steel` (receiver body + ejection port + rear tang)
  - `barrel_tapered` (barrel + front ramp sight blade + rear notch sight)
  - `trigger_guard` (metal guard + curved `trigger` child)
  - `bolt_assembly` (Empty, origin on receiver bore centerline so it rotates cleanly around local Y and slides backward along local -Y)
    - `bolt_body` (cylindrical polished steel bolt)
    - `bolt_handle` (swept-back right-side handle + round knob)
  - `magazine_floorplate` (bottom hinged plate, or detachable box mag if desired)
  - `scope_assembly` (Empty)
    - `scope_rings` (front & rear rings + rail base)
    - `scope_body` (tubes + flared objective/ocular bells)
    - `turret_top`, `turret_side`
    - `lens_front`, `lens_rear` (dark glossy tinted glass shader)

### 3. Materials (Procedural PBR)
- **Walnut Wood (`mat_walnut`)**: Warm rich brown procedural wood grain (`Noise` + `Wave` stretched along Y), satin clearcoat (`Roughness ~0.35`, `Specular ~0.5`).
- **Blued Steel (`mat_blued_steel`)**: Dark charcoal-blue metallic (`Metallic 1.0`, `Roughness 0.28–0.35`).
- **Matte Scope Aluminum (`mat_scope_black`)**: Deep anodized matte black (`Metallic 0.85`, `Roughness 0.42`).
- **Polished Bolt Steel (`mat_bolt_chrome`)**: Bright bare steel (`Metallic 1.0`, `Roughness 0.18`).
- **Rubber Buttpad (`mat_rubber`)**: Flat dark gray/black (`Metallic 0.0`, `Roughness 0.85`).
- **Scope Glass (`mat_lens`)**: Low-roughness dark blue-green reflective tint.

### 4. Keyframed Actions (24 fps)
Create separate Blender Actions using the named pivots:
1. `Idle` (1–48): subtle breathing sway on `rifle_root`.
2. `Aim_ADS` (1–12): smooth transition bringing `lens_rear` to camera optical axis.
3. `Fire_Recoil` (1–16): sharp backward kick (-Y) and upward muzzle pitch (+X rotation) on `rifle_root`, returning to resting pose.
4. `Bolt_Cycle` (1–24): `bolt_assembly` rotates up (~60° around local Y), slides back (-0.09 m along Y), slides forward, and rotates back down.
5. `Reload` (1–48): rifle tilts slightly left, `bolt_assembly` locks open, slight hand/mag drop dip on `magazine_floorplate` (or `rifle_root` bob), bolt closes.

### 5. Export & Sprite Rendering Block
At the bottom of the script, include clean toggleable functions:
- `export_glb(filepath)` — exports the rigged mesh + all actions to `.glb`/`.gltf`.
- `render_sprite_frames(action_name, camera_preset, out_dir, res=(1024, 576))` — switches to transparent film (`scene.render.film_transparent = True`), PNG RGBA output, and renders every frame of the specified action from either a `first_person` or `side_profile` camera preset.

Ensure the script runs cleanly in Blender 4.x without external asset dependencies or deprecated `Principled BSDF` socket names.
```
````

</details>

<details>
<summary>The other weapons in the pack</summary>

```markdown
# Additional Weapon Specifications for Claude

Reuse the master Blender 4.x prompt from `claude_master_prompt_bolt_action.md` — swap sections **1 (Dimensions)**, **2 (Named Pivots)**, and **4 (Actions)** with the corresponding entry below and attach that weapon's turnaround sheet.

---

## 1. .243 Lever-Action Rifle
**Reference:** `turnarounds/02_lever_action_243_turnaround.png`
- **Dimensions:** ~1.00 m overall, ~0.51 m barrel with full-length under-barrel tubular magazine, compact ~0.28 m scope.
- **Named Pivots (under `lever_root`):** `stock_wood`, `receiver_steel`, `barrel_mag_tube`, `lever_loop` (rotates forward/down ~70° around local X at its front pin), `hammer` (pivots rearward ~45°), `bolt_body` (slides rearward along -Y synced to `lever_loop`), `loading_gate` (right side), `trigger`, `scope_assembly`.
- **Actions:** `Idle`, `Aim_ADS`, `Fire_Recoil`, `Lever_Cycle` (drop lever + slide bolt + cock hammer + return), `Reload` (tilt slightly, feed cartridges through right-side loading gate).

---

## 2. Semi-Automatic Shotgun
**Reference:** `turnarounds/03_semi_auto_shotgun_12ga_turnaround.png`
- **Dimensions:** ~1.22 m overall, ~0.71 m ventilated-rib barrel with brass bead front sight, checkered walnut forend over tubular magazine.
- **Named Pivots (under `semi_shotgun_root`):** `stock_wood`, `forend_wood`, `receiver_steel`, `barrel_vent_rib`, `bolt_carrier` (slides rearward along -Y inside ejection port), `charging_handle` (child of `bolt_carrier`), `bolt_release_button` (right side), `loading_port` (bottom), `trigger`.
- **Actions:** `Idle`, `Aim_ADS`, `Fire_Recoil` (sharp kick + rapid `bolt_carrier` blowback cycle), `Reload` (roll slightly to feed shells into bottom loading port, tap `bolt_release_button`).

---

## 3. .44 Magnum Revolver
**Reference:** `turnarounds/04_revolver_44_magnum_turnaround.png`
- **Dimensions:** ~0.30 m overall, ~0.165 m (6.5 in) heavy underlug barrel, 6-shot fluted cylinder.
- **Named Pivots (under `revolver_root`):** `frame_steel`, `barrel_underlug`, `grip_walnut`, `cylinder_crane` (hinges out left around local Y), `cylinder_drum` (child of `cylinder_crane`, rotates 60° per shot around bore Y axis), `ejector_rod` (slides rearward along -Y), `hammer` (pivots rearward ~45°), `trigger`, `cylinder_latch` (left side).
- **Actions:** `Idle`, `Aim_ADS`, `Fire_Recoil` (snappy upward muzzle flip + hammer drop + 60° cylinder index), `Reload` (push latch, swing `cylinder_crane` out left, press `ejector_rod`, load rounds, snap cylinder closed).

---

## 4. Flintlock Rifle
**Reference:** `turnarounds/05_flintlock_rifle_turnaround.png`
- **Dimensions:** ~1.42 m overall, ~1.02 m octagonal barrel, full-length curly maple stock with brass buttplate, patch box, and ramrod thimbles.
- **Named Pivots (under `flintlock_root`):** `stock_maple`, `barrel_octagonal`, `brass_fittings` (buttplate, patch box lid, sideplate, trigger guard), `ramrod` (slides forward/out along +Y), `cock_flint` (pivots forward to strike frizzen), `frizzen` (hinges forward/up ~60°), `flash_pan`, `triggers_set`.
- **Actions:** `Idle`, `Aim_ADS`, `Fire_Recoil` (cock snaps forward, frizzen flips open, brief flash-pan smoke beat before heavy barrel kick), `Reload` (remove `ramrod`, tilt upright, pour powder/ball, seat with `ramrod` plunge, replace `ramrod`, half-cock + prime pan + close `frizzen`).

---

## 5. Recurve Bow (Released & Full Draw)
**Reference:** `turnarounds/06_recurve_bow_turnaround.png`
- **Dimensions:** ~1.52 m (60 in) tip-to-tip unflexed height, ~0.20 m brace height at rest, ~0.71 m (28 in) draw length at full draw.
- **Named Pivots / Rig (under `recurve_root`):** `riser_wood` (origin at grip center), `limb_upper` and `limb_lower` (or a simple 3-bone bend rig per limb, flexing rearward toward -Y at full draw), `string_mesh` (rigged with a center nock bone pulling straight back along -Y while limb-tip bones follow the flexed tips), `arrow_rest`.
- **Actions:** `Idle`, `Draw_Hold` (pull center nock bone back to full draw while flexing limbs using shape keys or limb bones), `Release_Fire` (snap string and limbs back to brace height with slight damped oscillation), `Nock_Arrow`.

---

## 6. Crossbow (Released & Cocked)
**Reference:** `turnarounds/07_crossbow_turnaround.png`
- **Dimensions:** ~0.92 m overall length, ~0.46 m axle-to-axle uncocked width (~0.36 m cocked), ~0.35 m power stroke along top rail.
- **Named Pivots / Rig (under `crossbow_root`):** `stock_composite`, `foot_stirrup`, `flight_rail`, `scope_assembly`, `limb_left` / `limb_right` (pivot/flex rearward toward -Y when cocked), `cam_left` / `cam_right` (rotate on limb tips), `string_mesh` (slides back along -Y to trigger latch), `safety_switch`, `trigger`.
- **Actions:** `Idle`, `Aim_ADS`, `Fire_Recoil` (snap `string_mesh` forward along +Y, limbs unflex, cams counter-rotate, subtle kick), `Cock_Reload` (pull `string_mesh` back to latch while flexing limbs and rotating cams, seat bolt on `flight_rail`).
```

</details>

<details>
<summary>Pump-action shotgun</summary>

```markdown
Pump-Action Shotgun

* Dimensions: ~1.22 m overall, ~0.71 m ventilated-rib barrel with brass bead front sight, grooved walnut sliding forend over tubular magazine.
* Named Pivots (under `pump_shotgun_root`): `stock_wood`, `receiver_steel`, `barrel_vent_rib`, `mag_tube`, `pump_forend` (slides rearward along -Y ~0.09 m), `action_bars` (child of `pump_forend`), `bolt_body` (slides rearward along -Y synced to `pump_forend`), `loading_port` (bottom), `trigger`.
* Actions: `Idle`, `Aim_ADS`, `Fire_Recoil`, `Pump_Cycle` (pull `pump_forend` + `bolt_body` back, eject hull, slide forward), `Reload` (roll slightly, feed shells into bottom loading port).
```

</details>

<details>
<summary>Compound bow</summary>

```markdown
Compound Bow (Released & Full Draw)

* Dimensions: ~0.81 m (32 in) axle-to-axle height, ~0.16 m brace height at rest, ~0.74 m (29 in) draw length at full draw.
* Named Pivots / Rig (under `compound_root`): `riser_camo` (origin at grip center), `sight_housing`, `arrow_rest`, `stabilizer`, `cable_guard`, `limb_upper` / `limb_lower` (flex slightly rearward toward -Y at full draw), `cam_upper` / `cam_lower` (rotate on limb axles as string draws), `string_mesh` (center nock/D-loop bone pulling back along -Y), `buss_cables`.
* Actions: `Idle`, `Draw_Hold` (pull center nock bone back while flexing limbs and rotating dual eccentric cams), `Release_Fire` (snap string forward, unflex limbs, counter-rotate cams with brief damped vibration), `Nock_Arrow`.
```

</details>

<details>
<summary>Pickup truck</summary>

```markdown
From gemini: Using the attached orthographic turnaround sheet as reference, write a self-contained Blender Python (`bpy`) script that procedurally builds this late-1990s American single-cab long-bed 4x4 farm pickup truck as a clean, animatable in-game asset, rigs it with named pivot empties, authors keyframed animations, and includes optional GLB and transparent-background PNG sprite-sheet export helpers.

### 1. Real-World Dimensions & Coordinate System
- Orientation: +Y forward (grille/bumper), +Z up, +X right (Blender standard)
- Overall length: ~5.40 m (213 in)
- Wheelbase: ~3.34 m (131.5 in)
- Overall width: ~1.95 m (77 in, excluding mirrors)
- Height (roofline): ~1.84 m (72.5 in)
- Bed length: ~2.44 m (8 ft long bed), corrugated inner bed floor with wheel-well humps
- Tires / Wheels: ~0.79 m (31 in) diameter all-terrain tires on 16 in steel work wheels

### 2. Scene Hierarchy & Named Pivots (Critical for Animation)
Parent everything under `truck_root` at ground level centered between the four tire contact patches:
- `truck_root` (Empty, Z = 0 at ground contact plane)
  - `chassis_frame` (ladder frame rails, axles, differential, exhaust pipe, rear tow hitch)
  - `body_shell` (fenders, hood seam, cab, roof, A/B pillars, rear cab wall)
    - `hood` (hinged at rear cowl edge, rotates upward around local X)
    - `door_left` / `door_right` (hinged at front A-pillar edge, rotates outward around local Z)
    - `tailgate` (hinged at bottom edge, rotates down 90° around local X)
    - `grille_front`, `bumper_front`, `bumper_rear` (chrome/steel trim)
    - `glass_windshield`, `glass_rear`, `glass_door_left`, `glass_door_right`
    - `mirrors_side`, `antenna`, `headlights`, `taillights`, `wipers`
  - `interior_cab` (bench seat, dash, steering wheel on `steering_pivot`, rearview mirror)
  - `wheel_fl` / `wheel_fr` (steering Empty rotating around local Z → child wheel mesh rotating around local X)
  - `wheel_rl` / `wheel_rr` (wheel meshes rotating around local X at axle center)

### 3. Materials (Procedural PBR)
- **Faded Forest Green Paint (`mat_truck_paint`)**: Deep muted green (`Base Color` slightly desaturated) with procedural edge wear, minor mud splatter near lower rocker panels/wheel wells, and subtle rust noise patches (`Roughness ~0.48–0.75`).
- **Weathered Bedliner (`mat_bed_scuffed`)**: Scuffed dark green/charcoal corrugated metal with dust/scratch noise (`Roughness ~0.72`).
- **Chrome Bumpers & Trim (`mat_chrome`)**: Slightly aged reflective steel (`Metallic 1.0`, `Roughness 0.22–0.32`).
- **Tire Rubber (`mat_tire`)**: Dark dusty matte rubber (`Metallic 0.0`, `Roughness 0.88`).
- **Steel Wheels (`mat_wheel_steel`)**: Dusty gray painted steel (`Metallic 0.8`, `Roughness 0.45`).
- **Cab Glass (`mat_glass`)**: Slightly dusty tinted glass (`Transmission`, low `Roughness`).

### 4. Keyframed Actions (24 fps)
Create separate Blender Actions using the named pivots:
1. `Idle_Engine` (1–48): subtle high-frequency engine vibration on `body_shell`.
2. `Drive_Forward` (1–24): continuous 360° wheel rotation on all four wheels with slight body pitch/roll damping.
3. `Door_Open_Close` (1–36): `door_left` swings open ~65° and closes smoothly.
4. `Tailgate_Drop` (1–24): `tailgate` swings down 90° flat to load gear or game.
5. `Hood_Open` (1–24): `hood` pivots up ~55° at the rear cowl hinge.

### 5. Export & Sprite Rendering Block
At the bottom of the script, include clean toggleable functions:
- `export_glb(filepath)` — exports the rigged mesh + all actions to `.glb`/`.gltf`.
- `render_sprite_frames(action_name, camera_preset, out_dir, res=(1024, 576))` — switches to transparent film (`scene.render.film_transparent = True`), PNG RGBA output, and renders every frame of the specified action from `side_profile`, `front_three_quarter`, or `rear_three_quarter` camera presets.

Ensure the script runs cleanly in Blender 4.x without external asset dependencies or deprecated `Principled BSDF` socket names.
```

</details>

## 4. Pictures of the menus

Claude wrote these and ran them itself through ElevenLabs, with Google's picture models. Buttons, texts and
lettering were drawn afterwards by a program.

**Main menu: the lodge**

```text
Very wide photorealistic panorama inside a cozy log hunting lodge at dawn, for the opening screen of a video game. Left half: a big window looking out on a misty autumn forest edge where a majestic whitetail buck stands in golden light, a stone fireplace with a small fire. Right half: warm log wall with a coat rack, a canoe paddle, a snowshoe pair up high, an old lantern on a side table low, and in the far right a large plain empty dark walnut plank board hanging on the log wall, completely blank, reaching from upper third to the bottom. Soft warm lamplight, rich wood tones, gentle depth, cinematic. No people, no guns, no text, no letters, no logos.
```

**The table behind the menu pages**

```text
Straight top-down photograph of an old rustic wooden table top in a hunting lodge, dark walnut planks with visible grain, evenly lit with warm lamplight from the top left. The middle of the table is completely empty. Only along the outer edges and corners lie a few small things partly cropped by the frame: a brass compass in the top left corner, a pair of leather gloves at the bottom edge center, a coffee mug at the top edge center, a few autumn oak leaves and an acorn in the right corners. No paper, no guns, no text, no letters.
```

**Trophy room wall**

```text
Straight-on photorealistic view of the interior log wall of a hunting lodge trophy room, warm brass picture lamp shining down on the right half of the wall, leaving a soft pool of light on empty logs where a trophy would hang. A stone fireplace mantel edge along the very bottom with two small candles at the far right, folded plaid wool blanket at the lower left. The wall itself is empty: no animals, no antlers, no pictures, no frames, no people, no guns, no text, no letters.
```

**Autumn meadow**

```text
Photorealistic autumn sunrise over a quiet meadow in the American Midwest, a whitetail buck and two does grazing near the tree line on the right, mist over a creek, red and gold maples, big soft sky filling the upper half. Calm postcard look, natural colors. No people, no text, no letters, no border.
```

**Equipment icons**

```text
Game icon sheet of hunting gear, exactly 4 columns by 4 rows, evenly spaced, each object alone in the middle of its square cell with wide empty space around it, nothing touching or overlapping between cells, photorealistic product renders, same soft light, slight three-quarter view, transparent background. Row 1: black binoculars; a pair of real deer antlers for rattling tied with a cord; a hanging canvas scent drip bag with a small nozzle; a rugged yellow handheld GPS receiver. Row 2: a wooden grunt tube deer call with rubber hose; a small can-shaped doe bleat call; a black twin-barrel rut roar call; a small amber glass bottle with a deer-free plain orange label. Row 3: a small green glass bottle with plain blank label; a green spray bottle with a plain blank label; a folded camouflage hunting jacket; a life-size plastic doe decoy standing, side view. Row 4: a metal ladder tree stand with a seat at the top, front view; a rifle telescopic sight; a front shooting rest made of a small sandbag on a wooden stand; a folded paper trail map. No text, no letters, no numbers.
```

**Weapon pictures**

```text
Catalog sheet of nine different hunting weapons for a hunting video game menu, exactly 3 columns by 3 rows, each shown alone and complete in exact side profile pointing left, horizontal, centered in its own wide cell with clear empty space around it, nothing overlapping, photorealistic product renders, same soft studio light, transparent background, unbranded. Row 1: scoped bolt-action rifle with walnut stock; lever-action rifle with walnut stock and brass-free dark receiver; pump-action shotgun with walnut stock. Row 2: semi-automatic slug shotgun with black synthetic stock and rifle sights; traditional wooden recurve bow lying horizontal with string; camouflage compound bow lying horizontal with cams and string. Row 3: modern hunting crossbow with camouflage stock, side view; old muzzleloader percussion rifle with long octagonal barrel and ramrod; large stainless revolver with long barrel and wooden grip. No text, no letters, no logos.
```

**Special trophies**

```text
Sheet of six taxidermy wall mounts for a hunting game's trophy room, exactly 3 columns by 2 rows, each alone and complete in the middle of its own cell with clear empty space around it, nothing overlapping, photorealistic, same warm soft light, front view turned slightly to the right, transparent background. Row 1: red fox shoulder mount on a dark walnut shield plaque; American crow perched full body on a branch fixed to a dark walnut plaque; whitetail buck shoulder mount with a huge wild non-typical rack with drop tines and many points, on a dark walnut shield plaque. Row 2: young whitetail button buck shoulder mount with only two tiny velvet bumps, no antlers, on a dark walnut shield plaque; reindeer shoulder mount with tall curved antlers and a glowing round red nose, on a dark walnut shield plaque; reindeer shoulder mount wearing a red Santa hat and a collar with small brass bells, on a dark walnut shield plaque. No text, no letters.
```

**Trophies up to 10 points**

```text
Sheet of six whitetail deer taxidermy wall mounts for a hunting game's trophy room, exactly 3 columns by 2 rows, each alone and complete in the middle of its own cell with clear empty space around it, nothing overlapping, photorealistic, same warm soft light, front view turned slightly to the right, each on an identical dark walnut shield plaque, transparent background. Row 1: a doe with no antlers at all; a young spike buck with exactly two short straight single antlers; a small buck with a 4 point rack, two short points on each side. Row 2: a buck with a small 6 point rack, three points on each side; a buck with a nice typical 8 point rack, four points on each side; a mature buck with a wide typical 10 point rack, five points on each side. Antlers grow larger from picture to picture. No text, no letters.
```

**Trophies from 12 points**

```text
Sheet of six big whitetail buck taxidermy wall mounts for a hunting game's trophy room, exactly 3 columns by 2 rows, each alone and complete in the middle of its own cell with clear empty space around it, nothing overlapping, photorealistic, same warm soft light, front view turned slightly to the right, each on an identical dark walnut shield plaque, transparent background. Racks grow from picture to picture. Row 1: heavy 12 point rack, six points on each side; heavy 14 point rack; very wide 16 point rack. Row 2: massive 18 point rack; enormous 20 point rack with thick beams; record-size 24 point rack, very tall and wide with many long points. No text, no letters.
```

**The sign on the chimney**

```text
A single hand-carved rustic wooden sign, photographed exactly from the front, for hanging on the stone chimney of a log cabin. Warm walnut-brown weathered wood with rough bark edges along the top and bottom. Upper two thirds: a deep relief carving of a rising sun with straight rays behind a ridge of pine trees, with a whitetail deer antler rack framing the sun left and right, edges darkened by wood burning. Lower third: a smooth recessed panel with deeply carved, burnt, very large and clearly readable capital letters in a sturdy slab serif, exactly this text in three centered lines: "IN TRIBUTE TO" (smaller), "SUNSTORM" (largest), "INTERACTIVE" (medium). Four old iron nails in the corners. Soft warm firelight from below right, cinematic realistic painting style, rich detail. Nearly square format, the sign fills the picture, isolated on a flat uniform pure green #00FF00 background, no cast shadow, no other objects, no other text.
```

## 5. Sounds

101 sounds from ElevenLabs, each made from one line of text. Those marked "loop" play on without a seam. The names are
the original game's names for the places where they are heard.

| Sound | Prompt | |
|---|---|---|
| an snd bigfoot | Huge unknown ape-like creature giving one long deep howling roar in a forest at a distance |  |
| an snd deer antler rub | Buck rubbing antlers hard on a small tree trunk, scraping bark, twigs shaking |  |
| an snd deer buck coo | White-tailed buck deep tending grunts, a few low guttural grunts in a row |  |
| an snd deer drop | Heavy deer body falling onto leaves and soft ground, one thud with rustle |  |
| an snd deer eat loop | Deer eating plants, quiet tearing of grass and soft chewing, close | loop |
| an snd deer grass loop | Deer walking slowly through grass, soft hoof steps and grass swish, steady | loop |
| an snd deer leaves loop | Deer walking slowly through dry autumn leaves, careful crunchy steps, steady | loop |
| an snd deer moo | White-tailed doe bleat, one soft nasal call |  |
| an snd deer run grass loop | Deer galloping over grass, fast soft thudding hoof beats, steady | loop |
| an snd deer run leaves loop | Deer galloping through dry leaves, fast hoof beats and loud leaf crunch, steady | loop |
| an snd deer run snow loop | Deer galloping through snow, fast muffled hoof beats, steady | loop |
| an snd deer snort 1 | White-tailed deer short nervous snort, one quick puff of air through the nose |  |
| an snd deer snort 2 | White-tailed deer alarm blow, one loud sharp nasal whoosh of air, close |  |
| an snd deer snow loop | Deer walking slowly through snow, soft crunchy steps, steady | loop |
| as snd animal 1 | Raccoon chittering and churring softly in the woods, short |  |
| as snd animal 2 | Red squirrel scolding chatter in a tree, short burst |  |
| as snd bird 1 | Black-capped chickadee calling chick-a-dee-dee-dee once, clean outdoors |  |
| as snd bird 2 | One American crow cawing once, at a small distance, clean |  |
| as snd bird 3 | Northern cardinal whistled song, clear slurred notes, clean outdoors |  |
| as snd bird 4 | Barred owl hooting call, eight deep hoots, at a small distance in woods |  |
| as snd bird 5 | Blue jay harsh call, two jeers, clean outdoors |  |
| as snd bird 6 | Woodpecker drumming on a dead tree, two short bursts, in a quiet forest |  |
| as snd bullfrog | American bullfrog croaking low, two deep croaks beside a pond |  |
| as snd canada goose | Canada geese honking as a few fly overhead, short |  |
| as snd chipmunk | Eastern chipmunk giving repeated sharp chips, about eight chips |  |
| as snd crickets | Many crickets chirping at night, steady, quiet outdoors | loop |
| as snd distant coyote 1 | One coyote giving a short yip and howl, far away at night |  |
| as snd distant coyote 2 | Two coyotes yipping and howling together briefly, far away |  |
| as snd distant jet | Passenger jet passing very high and far away, faint low rumble fading in and out |  |
| as snd distant prop plane | Small propeller airplane flying past far away, steady faint drone fading in and out |  |
| as snd distant shotgun | One shotgun shot very far away across the hills, muffled low boom |  |
| as snd distant train whistle | Freight train horn blowing very far away in a valley, lonely, faint |  |
| as snd eagle | Bald eagle call, series of high piping whistles, outdoors |  |
| as snd flycatcher | Eastern phoebe flycatcher song, raspy two-note call twice, clean outdoors |  |
| as snd fox bark | Red fox bark, two short hoarse barks in the woods |  |
| as snd fox run | Fox trotting quickly through dry leaves, light fast steps, short |  |
| as snd general wildlife loop | Quiet daytime forest ambience, a few far birds, very light air, calm | loop |
| as snd hawk screech 1 | Red-tailed hawk scream, one falling raspy screech, high in the sky |  |
| as snd hawk screech 2 | Red-tailed hawk, one shorter higher scream, high in the sky |  |
| as snd heavy rain loop | Heavy steady rain in a forest, dense drops on leaves, no thunder | loop |
| as snd howl wind loop | Cold howling wind over a mountain ridge, steady | loop |
| as snd insect 1 | One cicada buzzing, rising and fading, outdoors |  |
| as snd insect 2 | One katydid rasping three times, quiet evening |  |
| as snd insect 3 | One fly buzzing past the ear, close |  |
| as snd light rain loop | Light steady rain on leaves, soft, no thunder | loop |
| as snd light wind loop | Very light soft breeze outdoors, steady, quiet | loop |
| as snd lightning split | Lightning bolt striking a tree nearby, violent electric crack and splitting wood |  |
| as snd nightingale | Hermit thrush song, clear flute-like ethereal phrases, quiet forest at dusk |  |
| as snd other hunter firing | Two rifle shots by another hunter some distance away in the woods, echoing |  |
| as snd robin | American robin cheerful caroling song, short phrase, clean outdoors |  |
| as snd skylark | Eastern meadowlark song, clear descending whistles, open field, short |  |
| as snd snow mobile engine | Snowmobile engine driving past in the distance, two-stroke buzz fading in and out |  |
| as snd spring bugs loop | Spring peepers and insects in the evening, steady chorus, quiet | loop |
| as snd thunder clap | Close loud thunder clap with long rolling rumble after it |  |
| as snd thunder roll | Long low rolling thunder, far away, slowly fading |  |
| as snd wind grass russle loop | Light wind rustling through tall dry grass, steady | loop |
| as snd wind tree russle loop | Wind rustling through forest tree leaves, steady | loop |
| os snd breath out | Man slowly breathing in and then breathing out calmly through the mouth, close, quiet, steady |  |
| os snd buck call | Hunter blowing a deer grunt call tube, two deep drawn-out reedy grunts, close |  |
| os snd footstep grass | One soft boot step on grass, single step, quiet |  |
| os snd footstep leaves | One boot step on dry autumn leaves, crisp crunch, single step |  |
| os snd footstep snow | One boot step pressing into deep crunchy snow, close, single step |  |
| os snd grunt call | Hunter blowing a deer grunt call tube, one low raspy grunt, close |  |
| os snd hit decoy | Bullet hitting a hollow foam and plastic deer decoy, one dull hollow thump |  |
| os snd hit target | Bullet hitting a paper target on a wooden board, one short papery smack |  |
| os snd hit tree | Bullet hitting a tree trunk, one dull wooden thwack with small splinters |  |
| os snd rattle | Two deer antlers clashed and rattled together, hard bony clacks, close |  |
| os snd ricochet | Bullet ricochet whine flying away, one zing, outdoors |  |
| os snd rub scent | Rubbing a cloth on a sleeve a few times, soft fabric friction, close, dry |  |
| os snd rut call | Hunter using a doe bleat can call, one nasal bleat, close |  |
| os snd squirt scent | One quick squirt from a small plastic spray bottle, close, dry |  |
| os snd wind vane squeek 1 | Rusty metal hinge squeak, slow, one low creak |  |
| os snd wind vane squeek 2 | Rusty metal weather vane turning, one creaky squeak |  |
| os snd wind vane squeek 3 | Small rusty metal weather vane, one short high squeak |  |
| ws snd compound draw | Compound bow drawn slowly to full draw, light creak, cams turning, two seconds, close, dry |  |
| ws snd compound fire | Compound bow releasing one arrow, quick string thump and soft whoosh, close, dry |  |
| ws snd crossbow cock | Crossbow string latching into the trigger with one firm mechanical click, close, dry |  |
| ws snd crossbow draw | Crossbow string pulled back quickly, short creak of tension, close, dry |  |
| ws snd crossbow fire | Crossbow firing once, sharp string snap and bolt whoosh, close, dry |  |
| ws snd muzzle cock | Cocking the hammer of an old muzzleloader rifle, two heavy metallic clicks, close, dry |  |
| ws snd muzzle fire | Single black powder muzzleloader rifle shot outdoors, deep boomy bang, natural echo in the woods |  |
| ws snd muzzle prime | Pressing a percussion cap onto a muzzleloader nipple, one tiny metallic snap, close, dry |  |
| ws snd muzzle tamp | Ramrod pushing a patched ball down a muzzleloader rifle barrel, one short wooden and metal scrape with a soft thump, close, dry |  |
| ws snd pistol close magazine | Revolver cylinder swung shut with one solid metallic click, close, dry |  |
| ws snd pistol cock | Cocking the hammer of a revolver once, crisp ratcheting click, close, dry |  |
| ws snd pistol fire | Single large caliber revolver shot outdoors, sharp bang with short natural echo |  |
| ws snd pistol insert bullet | Loading cartridges one by one into a revolver cylinder, small metallic clicks, close, dry |  |
| ws snd recurve draw | Wooden recurve bow drawn quickly, short wooden creak, close, dry |  |
| ws snd recurve fire | Wooden recurve bow releasing one arrow, string twang and arrow whoosh flying away, close, dry |  |
| ws snd rifle 1 cock | Lever action rifle worked once, lever down and up, crisp metallic clack clack, close, dry |  |
| ws snd rifle 1 fire | Single lever action deer rifle shot outdoors, deep crack with echo rolling through a forest |  |
| ws snd rifle 1 shell insert | Rifle cartridge pressed into an internal magazine, metal click and scrape, close, dry |  |
| ws snd rifle 2 cock | Bolt action rifle bolt pushed forward and locked down, close, dry, one quick motion |  |
| ws snd rifle 2 fire | Single powerful bolt action hunting rifle shot outdoors, sharp crack and long natural echo over a valley |  |
| ws snd rifle 2 shell eject | Bolt action rifle ejecting one brass shell, metallic slide and small brass ping, close, dry |  |
| ws snd rifle 2 shell insert | One long rifle cartridge pushed down into a bolt action magazine, short metallic click, close, dry |  |
| ws snd shotgun 1 cock | Pump action shotgun racked once, fast clack clack, close, dry |  |
| ws snd shotgun 1 fire | Single 12 gauge shotgun blast outdoors, big low boom with short echo |  |
| ws snd shotgun 1 shell insert | One shotgun shell pushed into a pump shotgun tube magazine, plastic and metal click, close, dry |  |
| ws snd shotgun 2 fire | Single 12 gauge slug shot outdoors, heavy punchy boom with echo in the woods |  |
| ws snd shotgun 2 shell insert | One shotgun slug shell slid into a shotgun, single solid click, close, dry |  |

8 more have no prompt, because a short program computes them from tones and noise: mi snd add, mi snd attention, mi snd click, mi snd confirm, mi snd delete, mi snd mouseover, os snd beep, os snd breath in. (The last one is silence, as the
breath out already has both.) The voices of the
small animals, such as squirrels and birds, of the steps in water, and of the truck's tires and glass, are computed too ([critter_sounds.py](../tools/new-assets/critter_sounds.py)).

## 6. The guide's voice

84 lines, spoken by the same ElevenLabs voice as the guide in the Deer Hunter 1 mod. The words are new. "[hushed]" tells the
voice to speak quietly.

| Line | Text |
|---|---|
| vo added to trophy room 1 | That's one for the wall. I'm proud of that. |
| vo added to trophy room 2 | Well now, that'll look fine up there. |
| vo cheater 1 | [hushed] That's no way to hunt. |
| vo cheater 2 | [hushed] Your grandpa would be ashamed. |
| vo cheater 3 | [hushed] Feels a bit like cheating. |
| vo cheater 4 | [hushed] That one won't count. |
| vo cheater 5 | [hushed] Where's the sport in that? |
| vo choosing location 1 | So, where are we headed? |
| vo choosing location 2 | Pick a good spot for us. |
| vo deleted hunter 1 | So long, partner. |
| vo deleted hunter 2 | There goes another hunter. |
| vo deleted trophy room entry 1 | Well, that one's off the wall. |
| vo deleted trophy room entry 2 | Making room up there, I guess. |
| vo found dead buck | [hushed] Here he is. Good buck. |
| vo found dead doe | [hushed] Here she is. |
| vo game start up 1 | Coffee's on. Let's get going. |
| vo game start up 2 | Cold morning. Good day for deer. |
| vo game start up 3 | Morning. The woods are waiting. |
| vo game start up 5 | Boots on. Daylight's coming. |
| vo going to trophy room 1 | Every one of these has a story. |
| vo going to trophy room 2 | Let's have a look at the wall. |
| vo heard another hunter | [hushed] Sounds like somebody else is out here. |
| vo hit a target general 1 | That's a hit. |
| vo hit a target general 2 | Good, you're on the paper. |
| vo hit a target general 3 | There you go. |
| vo hit a target general 4 | Not bad. Now tighten it up. |
| vo hit a target in killzone 1 | Heart and lungs. That's perfect. |
| vo hit a target in killzone 2 | Right where it counts. |
| vo hit a target in killzone 3 | That deer wouldn't take a step. |
| vo hit to the left | Pulled it to the left. |
| vo hit to the right | Pulled it to the right. |
| vo hit too high | You're shooting high. |
| vo hit too low | A little low. |
| vo lets try that again | Alright, set up and take another. |
| vo missed a target bad 1 | Way off. Take your time. |
| vo missed a target bad 2 | That went clean over the hill. |
| vo missed a target bad 3 | I don't think you scared anything but the dirt. |
| vo missed a target general 1 | Missed it. Breathe, then squeeze. |
| vo missed a target general 2 | Nope, no hole in that one. |
| vo missed a target general 3 | Just past it. |
| vo reset to bore | Sights are back where they started. |
| vo saw lightning 1 | [hushed] Lightning. This is no place for a metal gun. |
| vo saw lightning 2 | [hushed] That was close. Stay off the ridge. |
| vo see bigfoot | [hushed] What in the world is that? |
| vo see doe | [hushed] Just a doe. Let her feed. |
| vo see fox 1 | [hushed] Hey there, fox. |
| vo see fox 2 | [hushed] Would you look at that. A fox. |
| vo see huge buck 1 | [hushed] Oh my. Look at that rack. |
| vo see huge buck 2 | [hushed] Don't move. That's the big one. |
| vo see huge buck 3 | [hushed] That's the buck folks tell stories about. |
| vo see large buck 1 | [hushed] That's a nice buck. Easy now. |
| vo see large buck 2 | [hushed] Good heavy rack on him. |
| vo see large buck 3 | [hushed] He's a shooter. |
| vo see small buck 1 | [hushed] Little buck. Give him a year. |
| vo see small buck 2 | [hushed] He's young yet. |
| vo see small buck 3 | [hushed] Small one over there. |
| vo see small buck 4 | [hushed] Not much on his head. I'd wait for his big brother. |
| vo seeing a blood trail 1 | [hushed] There's blood here. Follow it slow. |
| vo seeing a blood trail 2 | [hushed] Blood on the leaves. He came this way. |
| vo seeing an indicator 1 | [hushed] Fresh sign. |
| vo seeing an indicator 2 | [hushed] Look here. Something's been by. |
| vo seeing an indicator 3 | [hushed] He's using this trail. |
| vo seeing an indicator 4 | [hushed] Now that's worth a look. |
| vo seeing an indicator 5 | [hushed] They've been through here. |
| vo seeing an indicator 6 | [hushed] That can't be very old. |
| vo seeing an indicator 7 | [hushed] Good sign, right here. |
| vo selecting a weapon 1 | What are we carrying today? |
| vo selecting a weapon 2 | Pick something you trust. |
| vo selecting equipment 1 | What's going in the pack? |
| vo selecting equipment 2 | Don't pack more than you can carry. |
| vo shot and killed 1 | [hushed] He's down. Good clean shot. |
| vo shot and killed 2 | [hushed] He's down. |
| vo shot and missed 1 | [hushed] Missed him clean. |
| vo shot and missed 2 | [hushed] Over his back. |
| vo shot and missed 3 | [hushed] Shoot. Nothing. |
| vo shot and wounded 1 | [hushed] He's hit. Give him some time. |
| vo shot and wounded 2 | [hushed] Got him, but he's still going. |
| vo shot for fun 1 | [hushed] And what did that ever do to you? |
| vo shot for fun 2 | [hushed] Save your shells for the deer. |
| vo shot fox | [hushed] That was a fox. We came for deer. |
| vo starts to rain | [hushed] Here comes the rain. Deer don't mind it. |
| vo starts to snow | [hushed] Snow. Good for tracking. |
| vo waiting and no sign 1 | [hushed] Sure is quiet. |
| vo waiting and no sign 2 | [hushed] Nothing yet. Sit tight. |

## 7. What isn't here

- **The owner's own Gemini prompts.** The first snowy picture that set the look of the mod, the drawings of the
  weapons and the truck, the leaf and plant sheets, and the extra views and places such as the fire tower and the
  ruined cabin were asked for in Gemini directly. Only the pictures reached the project, so those prompts aren't known.
- **The deer.** The buck was made in Meshy for the Deer Hunter 1 mod, and its prompt isn't in this project's records.
- **Every message.** The first part is a choice. Short answers, questions about costs and the like are left out.
