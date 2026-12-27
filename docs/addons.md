# Blockbench-Add-ons: was blockforge schon kann, was übernommen wurde, was nicht

Durchgesehen am 26. und 27. Dezember 2026: alle 155 Einträge im offiziellen Verzeichnis [blockbench-plugins](https://github.com/JannisX11/blockbench-plugins).

## Was man darf

- Blockbench selbst steht unter GPL-3. Code daraus darf nicht in blockforge, weil blockforge eine andere Lizenz hat (PolyForm Noncommercial).
- Von den Add-ons mit eigenem Ordner haben 61 keine Lizenz. Ohne Lizenz ist Kopieren nicht erlaubt. Ein Teil steht unter GPL, ein Teil unter MIT.
- Funktionen und Ideen sind frei. Darum ist hier alles **selbst neu geschrieben** und kein Code übernommen.

## Vergleich

| Add-ons in Blockbench | In blockforge |
|---|---|
| geckolib, animation_utils | `build`, `pack`, `bbmodel` |
| optimize, simplify, duplicate_renamer, name_guard | `optimize`, `edit --rename`, `check` |
| baked_ambient_occlusion, ambient_occlusion | `bake-ao`, `render --ao` |
| shape_generator, repeat_it, clone_brush | `sphere`, `cylinder`, `rod`, **neu** `repeat`, `part`, `include` |
| vox_importer, gltf_importer, gltf_to_minecraft, mesh_to_cube_converter | `vox`, **neu** `mesh` |
| structure_importer, structure_to_model | **neu** `bau render`, `bau model`, dazu eine ganze Bausprache |
| voxel_shape_generator, voxel_shape_fabric_generator, shaper, hitbox_guard, block_multi_collisions | **neu** `hitbox` (Kreatur, Angriffsreichweite, VoxelShape) |
| menu_icon_exporter | **neu** `icon` |
| palette_swap, colour_gradient_generator, add_tint | `tex --hue/--tint`, **neu** `tex --ramp --near --colors --list` |
| let_there_be_noise, noise_composite | `style noise`, `paint`-Materialien |
| texture_stitcher, texture_downscaler, quick_box_uv_layout | `merge`, `tex --resize`, `repack` |
| bakery, easings, easing_peasy, true_mirror | `anim bake`, Easings in der `.bf`, `mirror`, `anim mirror` |
| animated_platforms (Füsse am Boden) | `check` (`anim-ground`), `anim ground`, **neu in 0.6** `anim walk` |
| reference_models | `compare`, `render --compare` |
| export_to_blender, obj_animation_export | `gltf` mit Knochen und Animationen, `obj` |
| resourcepack_packager, reexport_on_save, live_dev_reloader | `pack`, `build --assets`, `serve` |
| scene_recorder, cameras, armor_exploded_view | `render --turntable`, `--frames`, `--cam`, `--focus` |

## Eigene Add-ons

Statt fremder Programme lädt blockforge Add-ons, die nur aus Daten bestehen: Stilregeln, Farbreihen, Materialsätze, Bauteile, Vorlagen und Rezepte. Ein Add-on kann keinen Programmcode ausführen. Anleitung: `blockforge spec addon`. Eingebaut sind `minecraft` und `umr`.

## Bewusst weggelassen

- Alles, was nur der Bedienoberfläche dient (Menüs, Start-Bildschirm, Maus- und Tastensteuerung, Statistik).
- Formate anderer Spiele und Mods (Hytale, Vintage Story, Figura, CraftStudio, OptiFine und weitere).

## Noch nicht vorhanden

- Umgekehrte Kinematik für beliebige Knochen (`two_bone_ik`; für das Gehen macht das `anim walk`) und Bewegung aus der Wurzel (`root_motion_extractor`).
- PBR-Texturen (`pbr_preview`), Rüstungsbesätze (`armor_trim_editor`), Spieler-Skins.
- Animationen als Java-Code für Vanilla-Modelle (`animation_to_java`).
