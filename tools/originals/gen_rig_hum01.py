import sys
import math
import bpy

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
out_path = argv[0] if len(argv) > 0 else "tools/spike-gltf/boneco-teste.glb"
role = argv[1] if len(argv) > 1 else "teste"

bpy.ops.wm.read_factory_settings(use_empty=True)

# 1. Criar Armadura RI-HUM-01 (16 ossos)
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

# 2. Construir malha low-poly por blocos vinculados aos ossos
def add_box(name, loc, scale, bone_name):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc)
    obj = bpy.context.active_object
    obj.name = name
    obj.scale = scale
    bpy.ops.object.transform_apply(scale=True)
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add([v.index for v in obj.data.vertices], 1.0, "REPLACE")
    return obj

parts = [
    add_box("pelvis_m", (0, 0, 0.90), (0.34, 0.20, 0.18), "pelvis"),
    add_box("chest_m", (0, 0, 1.30), (0.42, 0.24, 0.38), "chest"),
    add_box("head_m", (0, 0, 1.70), (0.22, 0.22, 0.24), "head"),
    add_box("uarm_L", (0.36, 0, 1.32), (0.24, 0.12, 0.12), "upper_arm.L"),
    add_box("larm_L", (0.58, 0, 1.12), (0.22, 0.10, 0.10), "lower_arm.L"),
    add_box("uarm_R", (-0.36, 0, 1.32), (0.24, 0.12, 0.12), "upper_arm.R"),
    add_box("larm_R", (-0.58, 0, 1.12), (0.22, 0.10, 0.10), "lower_arm.R"),
    add_box("thigh_L", (0.12, 0, 0.65), (0.14, 0.14, 0.40), "thigh.L"),
    add_box("shin_L", (0.12, 0, 0.25), (0.12, 0.12, 0.40), "shin.L"),
    add_box("thigh_R", (-0.12, 0, 0.65), (0.14, 0.14, 0.40), "thigh.R"),
    add_box("shin_R", (-0.12, 0, 0.25), (0.12, 0.12, 0.40), "shin.R"),
]

# Acessórios de silhueta por papel
if role == "artesao":
    parts.append(add_box("mochila", (0, -0.20, 1.30), (0.30, 0.16, 0.34), "chest"))
elif role == "guerreiro":
    parts.append(add_box("escudo", (0.62, 0.12, 1.15), (0.08, 0.42, 0.56), "lower_arm.L"))
elif role == "intelectual":
    parts.append(add_box("pasta", (-0.60, 0.08, 1.05), (0.10, 0.28, 0.22), "lower_arm.R"))
elif role == "campones":
    parts.append(add_box("chapeu", (0, 0, 1.85), (0.42, 0.42, 0.06), "head"))
elif role == "agitador":
    parts.append(add_box("bandeira_haste", (0.62, 0.05, 1.45), (0.05, 0.05, 0.90), "lower_arm.L"))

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

# 3. 3 clipes de animação (idle_teste, walk_teste, hit_teste)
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

# 4. Exportar GLB sem compressão Draco/meshopt
bpy.ops.export_scene.gltf(
    filepath=out_path,
    export_format="GLB",
    use_selection=False,
    export_animations=True,
    export_skins=True,
    export_draco_mesh_compression_enable=False,
)
print("Exported", out_path)
