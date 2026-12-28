"""Gerador Blender 5.x de personagens low-poly estilizados com rig RI-HUM-01 (16 ossos),
materiais PBR (Principled BSDF) e acessorios modelados por funcao.

Uso:
  blender --background --python tools/originals/gen_rig_hum01.py -- <out.glb> <role>
"""
import sys
import math
import bpy

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
out_path = argv[0] if len(argv) > 0 else "tools/spike-gltf/boneco-teste.glb"
role = argv[1] if len(argv) > 1 else "teste"

bpy.ops.wm.read_factory_settings(use_empty=True)


def make_mat(name, rgba, roughness=0.72, metallic=0.0):
    mat = bpy.data.materials.new(name=name)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = rgba
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
    return mat


PALETTE_BY_ROLE = {
    "artesao": (0.72, 0.38, 0.14, 1.0),
    "guerreiro": (0.58, 0.16, 0.16, 1.0),
    "intelectual": (0.18, 0.36, 0.56, 1.0),
    "campones": (0.24, 0.48, 0.24, 1.0),
    "agitador": (0.76, 0.52, 0.12, 1.0),
    "pnj_defensor_milicia": (0.28, 0.32, 0.38, 1.0),
    "sudito_trabalhador": (0.46, 0.42, 0.34, 1.0),
    "teste": (0.45, 0.48, 0.52, 1.0),
}

mat_skin = make_mat("Pele", (0.78, 0.56, 0.40, 1.0), roughness=0.65)
mat_cloth = make_mat("Uniforme", PALETTE_BY_ROLE.get(role, (0.45, 0.48, 0.52, 1.0)), roughness=0.80)
mat_pants = make_mat("Calca", (0.18, 0.20, 0.24, 1.0), roughness=0.85)
mat_leather = make_mat("Couro", (0.30, 0.18, 0.10, 1.0), roughness=0.68)
mat_metal = make_mat("Metal", (0.56, 0.58, 0.62, 1.0), roughness=0.32, metallic=0.85)
mat_wood = make_mat("Madeira", (0.42, 0.26, 0.14, 1.0), roughness=0.78)
mat_hair = make_mat("Cabelo", (0.14, 0.10, 0.08, 1.0), roughness=0.82)
mat_accent = make_mat("Destaque", (0.90, 0.72, 0.20, 1.0), roughness=0.50)

# 1. Armadura RI-HUM-01 (16 ossos)
arm_data = bpy.data.armatures.new("RI-HUM-01")
arm_obj = bpy.data.objects.new("RI-HUM-01", arm_data)
bpy.context.collection.objects.link(arm_obj)
bpy.context.view_layer.objects.active = arm_obj
bpy.ops.object.mode_set(mode="EDIT")

bones_spec = [
    ("root", None, (0, 0, 0), (0, 0, 0.15)),
    ("pelvis", "root", (0, 0, 0.85), (0, 0, 0.98)),
    ("spine", "pelvis", (0, 0, 0.98), (0, 0, 1.22)),
    ("chest", "spine", (0, 0, 1.22), (0, 0, 1.48)),
    ("neck", "chest", (0, 0, 1.48), (0, 0, 1.58)),
    ("head", "neck", (0, 0, 1.58), (0, 0, 1.82)),
    ("shoulder.L", "chest", (0.12, 0, 1.42), (0.24, 0, 1.42)),
    ("upper_arm.L", "shoulder.L", (0.24, 0, 1.42), (0.48, 0, 1.22)),
    ("lower_arm.L", "upper_arm.L", (0.48, 0, 1.22), (0.68, 0, 1.02)),
    ("shoulder.R", "chest", (-0.12, 0, 1.42), (-0.24, 0, 1.42)),
    ("upper_arm.R", "shoulder.R", (-0.24, 0, 1.42), (-0.48, 0, 1.22)),
    ("lower_arm.R", "upper_arm.R", (-0.48, 0, 1.22), (-0.68, 0, 1.02)),
    ("thigh.L", "pelvis", (0.12, 0, 0.85), (0.12, 0, 0.45)),
    ("shin.L", "thigh.L", (0.12, 0, 0.45), (0.12, 0, 0.05)),
    ("thigh.R", "pelvis", (-0.12, 0, 0.85), (-0.12, 0, 0.45)),
    ("shin.R", "thigh.R", (-0.12, 0, 0.45), (-0.12, 0, 0.05)),
]

eb = arm_data.edit_bones
created = {}
for name, parent, head, tail in bones_spec:
    b = eb.new(name)
    b.head = head
    b.tail = tail
    if parent:
        b.parent = created[parent]
    created[name] = b

bpy.ops.object.mode_set(mode="OBJECT")


def finalize_part(obj, mat, bone_name, bevel_width=0.0):
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    if bevel_width > 0.0:
        bev = obj.modifiers.new(name="Bevel", type="BEVEL")
        bev.width = bevel_width
        bev.segments = 1
        bpy.ops.object.modifier_apply(modifier=bev.name)
    obj.data.materials.clear()
    obj.data.materials.append(mat)
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add([v.index for v in obj.data.vertices], 1.0, "REPLACE")
    return obj


def add_box(name, loc, scale, bone_name, mat, rot=(0, 0, 0), bevel=0.015):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return finalize_part(obj, mat, bone_name, bevel_width=bevel)


def add_cyl(name, loc, radius, depth, bone_name, mat, rot=(0, 0, 0), verts=10):
    bpy.ops.mesh.primitive_cylinder_add(vertices=verts, radius=radius, depth=depth, location=loc, rotation=rot)
    return finalize_part(bpy.context.active_object, mat, bone_name)


def add_sphere(name, loc, radius, bone_name, mat, scale=(1, 1, 1), segs=12, rings=8):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=radius, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    return finalize_part(obj, mat, bone_name)


parts = [
    # Quadril, cinto e fivela
    add_box("pelvis_m", (0, 0, 0.90), (0.34, 0.21, 0.18), "pelvis", mat_pants, bevel=0.03),
    add_box("belt_m", (0, 0, 0.99), (0.36, 0.23, 0.06), "pelvis", mat_leather, bevel=0.01),
    add_box("belt_buckle", (0, 0.125, 0.99), (0.08, 0.03, 0.065), "pelvis", mat_metal, bevel=0.005),
    # Cintura e tronco
    add_box("waist_m", (0, 0, 1.11), (0.33, 0.20, 0.22), "spine", mat_cloth, bevel=0.03),
    add_box("chest_m", (0, 0, 1.35), (0.43, 0.25, 0.30), "chest", mat_cloth, bevel=0.04),
    add_box("collar_m", (0, 0, 1.49), (0.24, 0.18, 0.06), "chest", mat_leather, bevel=0.01),
    # Ombreiras
    add_sphere("sh_L", (0.24, 0, 1.42), 0.10, "shoulder.L", mat_cloth, scale=(1.1, 1.0, 0.9), segs=10, rings=6),
    add_sphere("sh_R", (-0.24, 0, 1.42), 0.10, "shoulder.R", mat_cloth, scale=(1.1, 1.0, 0.9), segs=10, rings=6),
    # Pescoco, cabeca, cabelo e rosto
    add_cyl("neck_m", (0, 0, 1.54), 0.065, 0.12, "neck", mat_skin, verts=10),
    add_sphere("head_m", (0, 0, 1.71), 0.135, "head", mat_skin, scale=(0.95, 1.0, 1.08), segs=12, rings=8),
    add_sphere("hair_m", (0, -0.02, 1.76), 0.138, "head", mat_hair, scale=(1.0, 1.02, 0.78), segs=12, rings=6),
    add_box("nose_m", (0, 0.135, 1.70), (0.032, 0.045, 0.045), "head", mat_skin, bevel=0.008),
    add_box("brow_m", (0, 0.115, 1.75), (0.15, 0.04, 0.025), "head", mat_hair, bevel=0.005),
    # Braco esquerdo
    add_cyl("uarm_L", (0.36, 0, 1.32), 0.062, 0.28, "upper_arm.L", mat_cloth, rot=(0, math.radians(-50), 0), verts=10),
    add_sphere("elbow_L", (0.48, 0, 1.22), 0.055, "lower_arm.L", mat_cloth, segs=8, rings=6),
    add_cyl("larm_L", (0.58, 0, 1.12), 0.052, 0.26, "lower_arm.L", mat_skin, rot=(0, math.radians(-45), 0), verts=10),
    add_sphere("hand_L", (0.68, 0, 1.02), 0.058, "lower_arm.L", mat_skin, scale=(0.9, 1.0, 1.1), segs=8, rings=6),
    # Braco direito
    add_cyl("uarm_R", (-0.36, 0, 1.32), 0.062, 0.28, "upper_arm.R", mat_cloth, rot=(0, math.radians(50), 0), verts=10),
    add_sphere("elbow_R", (-0.48, 0, 1.22), 0.055, "lower_arm.R", mat_cloth, segs=8, rings=6),
    add_cyl("larm_R", (-0.58, 0, 1.12), 0.052, 0.26, "lower_arm.R", mat_skin, rot=(0, math.radians(45), 0), verts=10),
    add_sphere("hand_R", (-0.68, 0, 1.02), 0.058, "lower_arm.R", mat_skin, scale=(0.9, 1.0, 1.1), segs=8, rings=6),
    # Perna esquerda + bota
    add_cyl("thigh_L", (0.12, 0, 0.65), 0.082, 0.42, "thigh.L", mat_pants, verts=10),
    add_sphere("knee_L", (0.12, 0, 0.45), 0.072, "shin.L", mat_pants, segs=8, rings=6),
    add_cyl("shin_L", (0.12, 0, 0.25), 0.068, 0.36, "shin.L", mat_pants, verts=10),
    add_box("boot_L", (0.12, 0.04, 0.065), (0.14, 0.24, 0.13), "shin.L", mat_leather, bevel=0.02),
    # Perna direita + bota
    add_cyl("thigh_R", (-0.12, 0, 0.65), 0.082, 0.42, "thigh.R", mat_pants, verts=10),
    add_sphere("knee_R", (-0.12, 0, 0.45), 0.072, "shin.R", mat_pants, segs=8, rings=6),
    add_cyl("shin_R", (-0.12, 0, 0.25), 0.068, 0.36, "shin.R", mat_pants, verts=10),
    add_box("boot_R", (-0.12, 0.04, 0.065), (0.14, 0.24, 0.13), "shin.R", mat_leather, bevel=0.02),
]

# Acessorios detalhados por papel
if role == "artesao":
    parts += [
        add_box("mochila_corpo", (0, -0.20, 1.28), (0.32, 0.16, 0.36), "chest", mat_leather, bevel=0.025),
        add_box("mochila_aba", (0, -0.22, 1.44), (0.33, 0.18, 0.06), "chest", mat_accent, bevel=0.01),
        add_box("alca_L", (0.11, -0.02, 1.38), (0.04, 0.26, 0.18), "chest", mat_leather, bevel=0.008),
        add_box("alca_R", (-0.11, -0.02, 1.38), (0.04, 0.26, 0.18), "chest", mat_leather, bevel=0.008),
        add_cyl("martelo_cabo", (-0.70, 0.05, 1.05), 0.022, 0.42, "lower_arm.R", mat_wood, rot=(math.radians(90), 0, 0), verts=8),
        add_box("martelo_cabeca", (-0.70, 0.24, 1.05), (0.14, 0.08, 0.08), "lower_arm.R", mat_metal, bevel=0.01),
    ]
elif role == "guerreiro":
    parts += [
        add_box("escudo_base", (0.72, 0.10, 1.12), (0.05, 0.42, 0.58), "lower_arm.L", mat_wood, bevel=0.015),
        add_box("escudo_borda", (0.74, 0.10, 1.12), (0.03, 0.46, 0.62), "lower_arm.L", mat_metal, bevel=0.01),
        add_sphere("escudo_bossa", (0.77, 0.10, 1.12), 0.09, "lower_arm.L", mat_metal, scale=(0.5, 1.0, 1.0), segs=10, rings=6),
        add_box("pauldron_L", (0.26, 0, 1.47), (0.16, 0.24, 0.10), "shoulder.L", mat_metal, bevel=0.02),
        add_box("pauldron_R", (-0.26, 0, 1.47), (0.16, 0.24, 0.10), "shoulder.R", mat_metal, bevel=0.02),
        add_cyl("bastao_cabo", (-0.70, 0.10, 1.10), 0.025, 0.72, "lower_arm.R", mat_wood, rot=(math.radians(75), 0, 0), verts=8),
    ]
elif role == "intelectual":
    parts += [
        add_box("pasta_corpo", (-0.66, 0.06, 0.94), (0.09, 0.30, 0.24), "lower_arm.R", mat_leather, bevel=0.015),
        add_box("pasta_alca", (-0.66, 0.06, 1.08), (0.03, 0.12, 0.05), "lower_arm.R", mat_metal, bevel=0.005),
        add_box("oculos_arma", (0, 0.135, 1.725), (0.16, 0.02, 0.038), "head", mat_metal, bevel=0.004),
        add_cyl("megafone_cone", (0.70, 0.14, 1.08), 0.085, 0.22, "lower_arm.L", mat_accent, rot=(math.radians(90), 0, 0), verts=10),
    ]
elif role == "campones":
    parts += [
        add_cyl("chapeu_aba", (0, 0, 1.82), 0.27, 0.03, "head", mat_accent, verts=16),
        add_cyl("chapeu_copa", (0, 0, 1.89), 0.135, 0.12, "head", mat_accent, verts=12),
        add_box("bolsa_lat", (-0.19, -0.04, 0.96), (0.10, 0.16, 0.18), "pelvis", mat_leather, bevel=0.015),
        add_cyl("enxada_cabo", (0.70, 0.04, 1.18), 0.022, 0.92, "lower_arm.L", mat_wood, verts=8),
        add_box("enxada_lamina", (0.70, 0.12, 1.62), (0.16, 0.18, 0.03), "lower_arm.L", mat_metal, bevel=0.005),
    ]
elif role == "agitador":
    parts += [
        add_cyl("bandeira_haste", (0.70, 0.04, 1.48), 0.024, 1.18, "lower_arm.L", mat_wood, verts=8),
        add_box("bandeira_pano1", (0.70, -0.18, 1.86), (0.03, 0.42, 0.34), "lower_arm.L", mat_accent, bevel=0.005),
        add_box("bandeira_pano2", (0.72, -0.44, 1.84), (0.03, 0.26, 0.30), "lower_arm.L", mat_cloth, bevel=0.005),
        add_cyl("megafone_cone", (-0.70, 0.14, 1.08), 0.09, 0.24, "lower_arm.R", mat_metal, rot=(math.radians(90), 0, 0), verts=10),
    ]
elif role == "pnj_defensor_milicia":
    parts += [
        add_sphere("capacete", (0, 0, 1.77), 0.155, "head", mat_metal, scale=(1.02, 1.05, 0.85), segs=12, rings=8),
        add_box("viseira", (0, 0.14, 1.73), (0.18, 0.04, 0.055), "head", mat_pants, bevel=0.005),
        add_box("escudo_tatico", (0.72, 0.10, 1.10), (0.06, 0.44, 0.66), "lower_arm.L", mat_metal, bevel=0.015),
        add_cyl("bastao_tatico", (-0.70, 0.08, 1.06), 0.028, 0.56, "lower_arm.R", mat_pants, rot=(math.radians(80), 0, 0), verts=8),
    ]
elif role == "sudito_trabalhador":
    parts += [
        add_sphere("capacete_obra", (0, 0, 1.78), 0.15, "head", mat_accent, scale=(1.0, 1.06, 0.75), segs=12, rings=8),
        add_box("caixa_suprimentos", (0.66, 0.06, 1.00), (0.28, 0.22, 0.20), "lower_arm.L", mat_wood, bevel=0.015),
        add_box("colete", (0, 0, 1.32), (0.45, 0.27, 0.22), "chest", mat_accent, bevel=0.015),
    ]

bpy.ops.object.select_all(action="DESELECT")
for p in parts:
    p.select_set(True)
bpy.context.view_layer.objects.active = parts[0]
bpy.ops.object.join()
mesh_obj = bpy.context.active_object
mesh_obj.name = f"personagem_{role}"
mesh_obj.parent = arm_obj
mod = mesh_obj.modifiers.new(name="Armature", type="ARMATURE")
mod.object = arm_obj

# 3. Animacoes (idle_teste, walk_teste, hit_teste)
bpy.context.view_layer.objects.active = arm_obj
bpy.ops.object.mode_set(mode="POSE")
for pb in arm_obj.pose.bones:
    pb.rotation_mode = "XYZ"


def make_action(name, frames):
    act = bpy.data.actions.new(name=name)
    arm_obj.animation_data_create()
    arm_obj.animation_data.action = act
    for f, bone_rot in frames.items():
        bpy.context.scene.frame_set(f)
        for bname, rot in bone_rot.items():
            pb = arm_obj.pose.bones[bname]
            pb.rotation_euler = rot
            pb.keyframe_insert(data_path="rotation_euler", frame=f)
    track = arm_obj.animation_data.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, act)


make_action("idle_teste", {
    1: {"chest": (0.0, 0.0, 0.0)},
    15: {"chest": (0.04, 0.0, 0.0)},
    30: {"chest": (0.0, 0.0, 0.0)},
})
make_action("walk_teste", {
    1: {"thigh.L": (0.35, 0, 0), "thigh.R": (-0.35, 0, 0)},
    15: {"thigh.L": (-0.35, 0, 0), "thigh.R": (0.35, 0, 0)},
    30: {"thigh.L": (0.35, 0, 0), "thigh.R": (-0.35, 0, 0)},
})
make_action("hit_teste", {
    1: {"upper_arm.R": (0, 0, 0)},
    8: {"upper_arm.R": (-0.9, 0, 0.4)},
    20: {"upper_arm.R": (0, 0, 0)},
})

bpy.ops.object.mode_set(mode="OBJECT")

bpy.ops.export_scene.gltf(
    filepath=out_path,
    export_format="GLB",
    use_selection=False,
    export_animations=True,
    export_skins=True,
    export_draco_mesh_compression_enable=False,
)
print("Exported", out_path)
