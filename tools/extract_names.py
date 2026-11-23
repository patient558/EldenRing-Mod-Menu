"""Извлекает названия предметов (RU/EN) из архивов Elden Ring в JSON.

Использование:
    py -I tools/extract_names.py "C:/Games/ELDEN RING/Game" data/items.json

Работает только на чтение: архивы игры не изменяются.
Форматы взяты из SoulsFormatsNEXT (BHD5, DCX, BND4, FMG) и UXM (ключи, хеш путей).
"""
import base64
import ctypes
import json
import re
import struct
import sys
from pathlib import Path

from Crypto.Cipher import AES

sys.path.insert(0, str(Path(__file__).parent))
import regulation  # noqa: E402

KEYS_CS = Path(__file__).parent / "ref" / "ArchiveKeys.cs"
PARAM_DATA_RS = (Path(__file__).parent.parent / "crates" / "libeldenring"
                 / "src" / "codegen" / "param_data.rs")
ARCHIVES = ["Data0", "Data1", "Data2", "Data3", "DLC"]
LANGS = {"ru": "rusru", "en": "engus"}

# FMG-файлы внутри item_dlc02.msgbnd: имя -> категория. Варианты _dlc01/_dlc02 дополняют базовые.
FMG_CATEGORIES = {
    "WeaponName": "weapon",
    "ProtectorName": "armor",
    "AccessoryName": "talisman",
    "GoodsName": "goods",
    "GemName": "ash",
}

# Описания предметов: FMG -> категория. MagicCaption — запасной вариант для заклинаний.
CAPTION_CATEGORIES = {
    "WeaponCaption": "weapon",
    "ProtectorCaption": "armor",
    "AccessoryCaption": "talisman",
    "GoodsCaption": "goods",
    "GemCaption": "ash",
    "MagicCaption": "magic",
}


# ---------- ключи и хеши ----------

def load_er_keys():
    text = KEYS_CS.read_text(encoding="utf-8")
    block = text[text.index("EldenRingKeys"):text.index("ArmoredCore6Keys")]
    keys = {}
    for name, pem in re.findall(r'\["?@?"?([^"\]]+)"?\]\s*=\s*\n?\s*@"(-----BEGIN RSA PUBLIC KEY-----.*?-----END RSA PUBLIC KEY-----)', block, re.S):
        keys[name.replace("\\\\", "\\")] = pem
    if not keys:
        for name, pem in re.findall(r'\{\s*@?"([^"]+)",\s*\n?\s*@"(-----BEGIN RSA PUBLIC KEY-----.*?-----END RSA PUBLIC KEY-----)"', block, re.S):
            keys[name.replace("\\\\", "\\")] = pem
    return keys


def parse_rsa_pkcs1(pem):
    """PKCS#1 RSAPublicKey ::= SEQUENCE { modulus INTEGER, publicExponent INTEGER }."""
    der = base64.b64decode("".join(l for l in pem.splitlines() if "-----" not in l))

    def read_len(buf, i):
        n = buf[i]
        i += 1
        if n & 0x80:
            cnt = n & 0x7F
            n = int.from_bytes(buf[i:i + cnt], "big")
            i += cnt
        return n, i

    assert der[0] == 0x30
    _, i = read_len(der, 1)
    ints = []
    for _ in range(2):
        assert der[i] == 0x02
        ln, i = read_len(der, i + 1)
        ints.append(int.from_bytes(der[i:i + ln], "big"))
        i += ln
    return ints[0], ints[1]


def rsa_decrypt_bhd(data, pem):
    n, e = parse_rsa_pkcs1(pem)
    in_size = (n.bit_length() + 7) // 8
    out_size = in_size - 1
    out = bytearray()
    for off in range(0, len(data), in_size):
        block = int.from_bytes(data[off:off + in_size], "big")
        out += pow(block, e, n).to_bytes(out_size, "big")
    return bytes(out)


def path_hash(path):
    h = 0
    p = path.replace("\\", "/").lower()
    if not p.startswith("/"):
        p = "/" + p
    for c in p:
        h = (h * 0x85 + ord(c)) & 0xFFFFFFFFFFFFFFFF
    return h


# ---------- BHD5 / BDT ----------

def read_bhd5(buf):
    assert buf[:4] == b"BHD5", "bad BHD5 magic"
    test0, _, test1 = struct.unpack_from("<iii", buf, 0x14)
    is64 = test0 == 0 and test1 == 0
    if is64:
        bucket_count, buckets_off = struct.unpack_from("<qq", buf, 0x10)
    else:
        bucket_count, buckets_off = struct.unpack_from("<ii", buf, 0x10)
    entries = {}
    pos = buckets_off
    for _ in range(bucket_count):
        if is64:
            count, _flag, hdr_off = struct.unpack_from("<iiq", buf, pos)
            pos += 16
        else:
            count, hdr_off = struct.unpack_from("<ii", buf, pos)
            pos += 8
        for j in range(count):
            h, padded, unpadded, file_off, _sha_off, aes_off = struct.unpack_from("<QiiqqQ", buf, hdr_off + j * 40)
            aes = None
            if aes_off:
                key = buf[aes_off:aes_off + 16]
                rc = struct.unpack_from("<i", buf, aes_off + 16)[0]
                ranges = [struct.unpack_from("<qq", buf, aes_off + 20 + k * 16) for k in range(rc)]
                aes = (key, ranges)
            entries[h] = (padded, unpadded, file_off, aes)
    return entries


def read_bdt_file(bdt_path, entry):
    padded, unpadded, file_off, aes = entry
    with open(bdt_path, "rb") as f:
        f.seek(file_off)
        data = bytearray(f.read(padded))
    if aes:
        key, ranges = aes
        cipher = AES.new(key, AES.MODE_ECB)
        for start, end in ranges:
            if start == -1 or end == -1 or start == end:
                continue
            data[start:end] = cipher.decrypt(bytes(data[start:end]))
    if unpadded > 0:
        data = data[:unpadded]
    return bytes(data)


# ---------- DCX (KRAK через oo2core игры) ----------

class Oodle:
    def __init__(self, game_dir):
        self.dll = ctypes.WinDLL(str(Path(game_dir) / "oo2core_6_win64.dll"))
        f = self.dll.OodleLZ_Decompress
        f.restype = ctypes.c_longlong
        f.argtypes = [ctypes.c_char_p, ctypes.c_longlong, ctypes.c_char_p, ctypes.c_longlong,
                      ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_void_p, ctypes.c_longlong,
                      ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_longlong, ctypes.c_int]
        self.fn = f

    def decompress(self, comp, size):
        out = ctypes.create_string_buffer(size)
        n = self.fn(comp, len(comp), out, size, 0, 0, 0, None, 0, None, None, None, 0, 3)
        if n != size:
            raise RuntimeError(f"Oodle decompress failed: {n} != {size}")
        return out.raw


def dcx_decompress(buf, oodle):
    assert buf[:4] == b"DCX\0", "not DCX"
    unc, comp = struct.unpack_from(">II", buf, 0x1C)
    algo = buf[0x28:0x2C]
    if algo != b"KRAK":
        raise RuntimeError(f"unsupported DCX type {algo!r}")
    data_off = 0x4C
    return oodle.decompress(buf[data_off:data_off + comp], unc)


# ---------- BND4 / FMG ----------

def read_bnd4(buf):
    assert buf[:4] == b"BND4"
    big_endian = buf[9] == 1
    assert not big_endian
    count = struct.unpack_from("<i", buf, 0x0C)[0]
    hdr_size = struct.unpack_from("<q", buf, 0x20)[0]
    unicode = buf[0x30] == 1
    files = {}
    for i in range(count):
        p = 0x40 + i * hdr_size
        if hdr_size == 0x24:
            comp_size, unc_size, data_off, _id, name_off = struct.unpack_from("<qqiii", buf, p + 8)
        elif hdr_size == 0x28:
            comp_size, unc_size, data_off, _id, name_off = struct.unpack_from("<qqqii", buf, p + 8)
        else:
            raise RuntimeError(f"unexpected BND4 file header size {hdr_size:#x}")
        if unicode:
            end = name_off
            while buf[end:end + 2] != b"\0\0":
                end += 2
            name = buf[name_off:end].decode("utf-16-le")
        else:
            name = buf[name_off:buf.index(b"\0", name_off)].decode("shift_jis")
        files[name.replace("\\", "/").rsplit("/", 1)[-1]] = buf[data_off:data_off + comp_size]
    return files


def read_fmg(buf):
    assert buf[0] == 0 and buf[1] == 0, "unexpected FMG header"
    version = buf[2]
    wide = version == 2
    group_count = struct.unpack_from("<i", buf, 0x0C)[0]
    if wide:
        str_offsets_off = struct.unpack_from("<q", buf, 0x18)[0]
        groups_off, group_size, off_size = 0x28, 16, 8
    else:
        str_offsets_off = struct.unpack_from("<i", buf, 0x14)[0]
        groups_off, group_size, off_size = 0x1C, 12, 4
    out = {}
    for g in range(group_count):
        idx, first, last = struct.unpack_from("<iii", buf, groups_off + g * group_size)
        for j in range(last - first + 1):
            o = str_offsets_off + (idx + j) * off_size
            s_off = struct.unpack_from("<q" if wide else "<i", buf, o)[0]
            if s_off <= 0:
                continue
            end = s_off
            while buf[end:end + 2] != b"\0\0":
                end += 2
            text = buf[s_off:end].decode("utf-16-le").strip()
            if text and text not in ("[ERROR]", "%null%"):
                out[first + j] = text
    return out


# ---------- главное ----------

def main():
    game_dir = Path(sys.argv[1] if len(sys.argv) > 1 else r"C:\Games\ELDEN RING\Game")
    out_path = Path(sys.argv[2] if len(sys.argv) > 2 else Path(__file__).parent.parent / "data" / "items.json")

    keys = load_er_keys()
    missing = [a for a in ARCHIVES if a not in keys]
    if missing:
        raise SystemExit(f"no keys for {missing}; found {list(keys)}")

    oodle = Oodle(game_dir)
    wanted = {lang: path_hash(f"/msg/{folder}/item_dlc02.msgbnd.dcx") for lang, folder in LANGS.items()}
    found = {}
    for arc in ARCHIVES:
        bhd = (game_dir / f"{arc}.bhd").read_bytes()
        if bhd[:4] != b"BHD5":
            bhd = rsa_decrypt_bhd(bhd, keys[arc])
        entries = read_bhd5(bhd)
        for lang, h in wanted.items():
            if lang not in found and h in entries:
                found[lang] = read_bdt_file(game_dir / f"{arc}.bdt", entries[h])
                print(f"{lang}: found in {arc}")
    if len(found) != len(LANGS):
        raise SystemExit(f"msgbnd not found for {set(LANGS) - set(found)}")

    names = {}  # (fmg category, id) -> {lang: name}
    in_base = set()  # (fmg category, id), встреченные в FMG базовой игры
    places = {}  # PlaceName id -> {lang: name}
    captions = {}  # (caption category, id) -> {lang: text}
    npc_names = {}  # NpcName id -> {lang: name}
    for lang, raw in found.items():
        bnd = read_bnd4(dcx_decompress(raw, oodle))
        for fname, data in bnd.items():
            stem = fname.rsplit(".", 1)[0]
            base = re.sub(r"_dlc0\d$", "", stem)
            if base == "PlaceName":
                for pid, text in read_fmg(data).items():
                    places.setdefault(pid, {})[lang] = text
                continue
            if base == "NpcName":
                for nid, text in read_fmg(data).items():
                    npc_names.setdefault(nid, {})[lang] = text
                continue
            if base in CAPTION_CATEGORIES:
                cap_cat = CAPTION_CATEGORIES[base]
                for cid, text in read_fmg(data).items():
                    captions.setdefault((cap_cat, cid), {})[lang] = text
                continue
            cat = FMG_CATEGORIES.get(base)
            if not cat:
                continue
            for item_id, text in read_fmg(data).items():
                names.setdefault((cat, item_id), {})[lang] = text
                if base == stem:
                    in_base.add((cat, item_id))

    params = regulation.load_params(game_dir, oodle, read_bnd4, PARAM_DATA_RS, {
        "EquipParamWeapon.param": "EquipParamWeapon",
        "EquipParamProtector.param": "EquipParamProtector",
        "EquipParamAccessory.param": "EquipParamAccessory",
        "EquipParamGoods.param": "EquipParamGoods",
        "EquipParamGem.param": "EquipParamGem",
        "BonfireWarpParam.param": "BonfireWarpParam",
    })
    items = build_items(names, in_base, params)
    attach_captions(items, captions)

    graces = build_graces(places, params["BonfireWarpParam"])
    graces_path = out_path.with_name("graces.json")
    graces_path.write_text(json.dumps(graces, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
    print(f"wrote {len(graces)} graces to {graces_path}")

    npcs = build_npcs(npc_names)
    npcs_path = out_path.with_name("npcs.json")
    npcs_path.write_text(json.dumps(npcs, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"wrote {len(npcs)} npcs to {npcs_path} ({sum(1 for n in npcs if n['ru_from_game'])} names from game)")

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(items, ensure_ascii=False, separators=(",", ":")), encoding="utf-8")
    counts = {}
    for it in items:
        counts[it["cat"]] = counts.get(it["cat"], 0) + 1
    print(f"wrote {len(items)} items to {out_path}: {counts}")


# Старшие биты ID, по которым игра различает тип предмета при выдаче.
SPAWN_PREFIX = {"weapon": 0x00000000, "armor": 0x10000000, "talisman": 0x20000000,
                "goods": 0x40000000, "ash": 0x80000000}
SPELL_GOODS_TYPES = {5, 16, 17, 18}
SPIRIT_GOODS_TYPES = {7, 8}
RUNE_ITEM = re.compile(r"Golden Rune|Hero's Rune|Lord's Rune|Numen's Rune|Rune of an Unsung Hero|Broken Rune|Marika's Rune")
AFFINITY_STEPS = range(0, 1300, 100)


def is_valid_name(text):
    return bool(text) and not text.startswith(("[ERROR]", "<", "#")) and "dummy" not in text.lower()


def build_items(names, in_base, params):
    weapon = params["EquipParamWeapon"]
    protector = params["EquipParamProtector"]
    accessory = params["EquipParamAccessory"]
    goods = params["EquipParamGoods"]
    gem = params["EquipParamGem"]

    items = []
    for (fmg_cat, item_id), n in sorted(names.items()):
        ru, en = n.get("ru"), n.get("en")
        if not is_valid_name(en) or not is_valid_name(ru or en):
            continue
        entry = {"ru": ru or en, "en": en, "dlc": (fmg_cat, item_id) not in in_base}

        if fmg_cat == "weapon":
            # Пропитки и уровни — отдельные ID; в список попадает только базовый вариант.
            if item_id % 10000 != 0 or item_id not in weapon.rows:
                continue
            wep_type = weapon.get(item_id, "wep_type")
            if wep_type in (0, 33):  # 33 = «без оружия»
                continue
            max_up = 25 if weapon.get(item_id, "origin_equip_wep11") not in (-1, 0, None) else (
                10 if weapon.get(item_id, "origin_equip_wep1") not in (-1, 0, None) else 0)
            affinities = [a for a in AFFINITY_STEPS if item_id + a in weapon.rows]
            entry.update(cat="weapon", sub=wep_type, max_up=max_up, aff=affinities,
                         ammo=wep_type in (81, 83, 85, 86))
        elif fmg_cat == "armor":
            if item_id not in protector.rows:
                continue
            part = protector.get(item_id, "protector_category")
            if part not in (0, 1, 2, 3):
                continue
            entry.update(cat="armor", sub=part)
        elif fmg_cat == "talisman":
            if item_id not in accessory.rows:
                continue
            entry.update(cat="talisman", sub=0)
        elif fmg_cat == "ash":
            if item_id not in gem.rows:
                continue
            entry.update(cat="ash", sub=0)
        elif fmg_cat == "goods":
            if item_id not in goods.rows:
                continue
            gtype = goods.get(item_id, "goods_type")
            max_num = goods.get(item_id, "max_num") or 1
            if gtype in SPELL_GOODS_TYPES:
                cat = "spell"
            elif gtype in SPIRIT_GOODS_TYPES:
                cat = "spirit"
            elif RUNE_ITEM.search(en) and gtype == 0:
                cat = "rune"
            else:
                cat = "goods"
            entry.update(cat=cat, sub=gtype, max_num=max(1, max_num))
        else:
            continue

        if entry["cat"] == "spirit":
            # +1…+10 — отдельные ID подряд; оставляем базовый прах и число уровней.
            if UPGRADE_SUFFIX.search(en):
                continue
            entry["max_up"] = sum(1 for k in range(1, 11) if item_id + k in goods.rows)

        entry["id"] = (SPAWN_PREFIX[fmg_cat] + item_id) & 0xFFFFFFFF
        entry["base"] = item_id
        items.append(entry)

    seen, unique = set(), []
    for it in items:
        key = (it["cat"], it["en"])
        if key not in seen:
            seen.add(key)
            unique.append(it)
    return unique


UPGRADE_SUFFIX = re.compile(r" \+\d+$")

CAT_TO_CAPTION = {"weapon": "weapon", "armor": "armor", "talisman": "talisman", "ash": "ash",
                  "goods": "goods", "rune": "goods", "spirit": "goods", "spell": "goods"}


def attach_captions(items, captions):
    """Добавляет описание предмета (desc_ru / desc_en), если оно есть в игре."""
    for it in items:
        cap = captions.get((CAT_TO_CAPTION[it["cat"]], it["base"]), {})
        if it["cat"] == "spell" and not cap:
            cap = captions.get(("magic", it["base"]), {})
        for lang in ("ru", "en"):
            text = cap.get(lang, "").strip()
            if text and not text.startswith("[ERROR]") and text != "%null%":
                it["desc_" + lang] = text

NPCS_SRC = Path(__file__).parent / "npcs_src.json"


def build_npcs(npc_names):
    """Список NPC для воскрешения: флаги из npcs_src.json, русские имена — из NpcName игры."""
    src = json.loads(NPCS_SRC.read_text(encoding="utf-8"))
    en_to_ru, short_to_ru = {}, {}
    for n in npc_names.values():
        if n.get("en") and n.get("ru"):
            en_to_ru.setdefault(n["en"].lower(), n["ru"])
            # «Fia, the Deathbed Companion» -> «fia»: в игре имена часто с титулом.
            short_to_ru.setdefault(n["en"].split(",")[0].strip().lower(), n["ru"].split(",")[0].strip())
    out = []
    for kind, entries in (("block", src["npcs"]), ("defeat", src["defeat_only"])):
        for e in entries:
            ru = en_to_ru.get(e["en"].lower()) or short_to_ru.get(e["en"].split(",")[0].strip().lower())
            out.append({
                "en": e["en"], "ru": ru or e["ru_fallback"], "ru_from_game": ru is not None,
                "kind": kind, "flag": e.get("base", e.get("flag")),
                "vanish": e.get("vanish", []), "dlc": e.get("dlc", False),
                "loc_en": e["loc_en"], "loc_ru": e["loc_ru"],
            })
    return out


WARP_RS = (Path(__file__).parent.parent / "vendor" / "eldenring-practice-tool-main"
           / "practice-tool" / "src" / "widgets" / "warp.rs")


def build_graces(places, bonfire):
    """Список благодатей из practice tool + русские названия из PlaceName.

    Регион в practice tool записан как «[Регион] Название»; русский регион
    ищется по совпадению английского текста в PlaceName.
    """
    text = WARP_RS.read_text(encoding="utf-8")
    en_to_place = {}
    for pid, n in places.items():
        if "en" in n:
            en_to_place.setdefault(n["en"], pid)
    entity_to_text = {}
    for row_id in bonfire.rows:
        entity = bonfire.get(row_id, "bonfire_entity_id")
        if entity:
            entity_to_text[entity] = bonfire.get(row_id, "text_id1")

    graces = []
    for full, entity in re.findall(r'\("(\[[^"]+)",\s*(\d+)\)', text):
        m = re.match(r"\[(.+?)\]\s*(.*)", full)
        if not m:
            continue
        region_en, name_en = m.group(1), m.group(2) or m.group(1)
        entity = int(entity)
        # practice tool хранит entity id + 1000 (и вычитает 1000 перед варпом)
        name = places.get(entity_to_text.get(entity - 1000), {})
        region_pid = en_to_place.get(region_en) or en_to_place.get(region_en.replace(" - ", ", "))
        region = places.get(region_pid, {})
        graces.append({
            "id": entity,
            "en": name.get("en", name_en), "ru": name.get("ru", name_en),
            "region_en": region_en, "region_ru": region.get("ru", region_en),
        })
    return graces


if __name__ == "__main__":
    main()
