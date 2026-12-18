#!/usr/bin/env python3
"""Gera boneco-teste.glb (spike 004, descartavel).

Geometria: 3 primitivas low-poly via trimesh (caixa=corpo, esfera=cabeca,
cilindro=braco). Animacoes: 3 clipes de NOI (sem skinning) injetados por
reescrita manual dos chunks GLB (JSON+BIN), porque trimesh nao exporta
animacao. Clipes: idle_teste, walk_teste, hit_teste (rotacao/translacao
em nos, in-place, sem root motion). NENHUM skin/rig: RI-HUM-01 nao e
verificado aqui [NV sem Blender].
"""
import json, struct, math, sys
import trimesh
import numpy as np
from trimesh.visual import ColorVisuals

OUT = sys.argv[1] if len(sys.argv) > 1 else "boneco-teste.glb"

def prim(mesh, node, transform, rgba):
    mesh.apply_transform(transform)
    mesh.visual = ColorVisuals(mesh, face_colors=np.array([[*rgba, 255]], dtype=np.uint8).repeat(len(mesh.faces), axis=0))
    return mesh, node

scene = trimesh.Scene()
# corpo: caixa 0.6 x 1.0 x 0.35 centrada em y=0.9 (origem nos pes)
m, n = prim(trimesh.creation.box(extents=[0.6, 1.0, 0.35]), "corpo",
            trimesh.transformations.translation_matrix([0, 0.9, 0]), (180, 90, 60))
scene.add_geometry(m, node_name=n)
# cabeca: esfera raio 0.22 em y=1.65
m, n = prim(trimesh.creation.icosphere(subdivisions=2, radius=0.22), "cabeca",
            trimesh.transformations.translation_matrix([0, 1.65, 0]), (220, 180, 140))
scene.add_geometry(m, node_name=n)
# braco: cilindro raio 0.07 altura 0.7 em x=0.45, y=1.05
m, n = prim(trimesh.creation.cylinder(radius=0.07, height=0.7, sections=10), "braco",
            trimesh.transformations.translation_matrix([0.45, 1.05, 0]), (120, 120, 160))
scene.add_geometry(m, node_name=n)

glb_bytes = scene.export(file_type="glb")
print(f"trimesh GLB base: {len(glb_bytes)} bytes")

# ---- parse GLB ----
magic, version, length = struct.unpack_from("<III", glb_bytes, 0)
assert magic == 0x46546C67 and version == 2
off = 12
json_chunk_len, json_type = struct.unpack_from("<II", glb_bytes, off); off += 8
gltf = json.loads(glb_bytes[off:off+json_chunk_len]); off += json_chunk_len
bin_len, bin_type = struct.unpack_from("<II", glb_bytes, off); off += 8
bin_data = bytearray(glb_bytes[off:off+bin_len])
print("nodes:", [nd.get("name") for nd in gltf["nodes"]])
print("meshes:", len(gltf["meshes"]), "tris:", sum(len(a["indices"] and [0]) for a in []) or
      [acc["count"]//3 for acc in gltf["accessors"] if acc["type"]=="SCALAR"][:6])

node_idx = {nd.get("name"): i for i, nd in enumerate(gltf["nodes"])}

def append_accessor(data: bytes, comp_type: int, count: int, acc_type: str, mn=None, mx=None):
    while len(bin_data) % 4: bin_data.append(0)
    bv_idx = len(gltf["bufferViews"])
    gltf["bufferViews"].append({"buffer": 0, "byteOffset": len(bin_data), "byteLength": len(data)})
    bin_data.extend(data)
    acc = {"bufferView": bv_idx, "componentType": comp_type, "count": count, "type": acc_type}
    if mn is not None: acc["min"] = mn
    if mx is not None: acc["max"] = mx
    gltf["accessors"].append(acc)
    return len(gltf["accessors"]) - 1

def times_acc(times):
    b = struct.pack("<%df" % len(times), *times)
    return append_accessor(b, 5126, len(times), "SCALAR", [min(times)], [max(times)])

def quats_acc(quats):  # xyzw f32
    flat = [c for q in quats for c in q]
    b = struct.pack("<%df" % len(flat), *flat)
    return append_accessor(b, 5126, len(quats), "VEC4")

def vec3s_acc(vecs):
    flat = [c for v in vecs for c in v]
    b = struct.pack("<%df" % len(flat), *flat)
    return append_accessor(b, 5126, len(vecs), "VEC3")

def qz(angle):  # rotacao em Z como quat xyzw
    return [0.0, 0.0, math.sin(angle/2), math.cos(angle/2)]
def qx(angle):
    return [math.sin(angle/2), 0.0, 0.0, math.cos(angle/2)]

def clip(name, channels):
    """channels: list of (node_name, path, interp_values_accessor_fn(times))"""
    samplers, chans = [], []
    for node_name, path, times, values_acc in channels:
        t_acc = times_acc(times)
        v_acc = values_acc
        samplers.append({"input": t_acc, "output": v_acc, "interpolation": "LINEAR"})
        chans.append({"sampler": len(samplers)-1, "target": {"node": node_idx[node_name], "path": path}})
    return {"name": name, "samplers": samplers, "channels": chans}

braco = node_idx["braco"]; corpo = node_idx["corpo"]

animations = []
# idle_teste 2s: braco oscila +-0.15 rad Z, corpo sobe/desce 0.02
animations.append(clip("idle_teste", [
    ("braco", "rotation", [0.0, 1.0, 2.0], quats_acc([qz(0.0), qz(0.15), qz(0.0)])),
    ("corpo", "translation", [0.0, 1.0, 2.0], vec3s_acc([[0,0,0],[0,0.02,0],[0,0,0]])),
]))
# walk_teste 1s: braco balanca +-0.5, corpo bob 0.03 (2 ciclos)
animations.append(clip("walk_teste", [
    ("braco", "rotation", [0.0, 0.25, 0.5, 0.75, 1.0], quats_acc([qz(0.5), qz(0.0), qz(-0.5), qz(0.0), qz(0.5)])),
    ("corpo", "translation", [0.0, 0.25, 0.5, 0.75, 1.0], vec3s_acc([[0,0,0],[0,0.03,0],[0,0,0],[0,0.03,0],[0,0,0]])),
]))
# hit_teste 0.5s: corpo inclina X -0.3 rad e volta (contato ~t=0.15)
animations.append(clip("hit_teste", [
    ("corpo", "rotation", [0.0, 0.15, 0.5], quats_acc([qx(0.0), qx(-0.3), qx(0.0)])),
]))
gltf["animations"] = animations
gltf["buffers"][0]["byteLength"] = len(bin_data)
gltf["asset"]["generator"] = "spike-gltf gen_boneco.py (trimesh+manual GLB rewrite)"

json_bytes = json.dumps(gltf, separators=(",", ":")).encode()
while len(json_bytes) % 4: json_bytes += b" "
while len(bin_data) % 4: bin_data.append(0)
total = 12 + 8 + len(json_bytes) + 8 + len(bin_data)
out = struct.pack("<III", 0x46546C67, 2, total)
out += struct.pack("<II", len(json_bytes), 0x4E4F534A) + json_bytes
out += struct.pack("<II", len(bin_data), 0x004E4942) + bytes(bin_data)
open(OUT, "wb").write(out)
print(f"wrote {OUT}: {len(out)} bytes, animations={[a['name'] for a in animations]}")
