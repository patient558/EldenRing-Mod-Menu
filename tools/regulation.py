"""Чтение regulation.bin: расшифровка, DCX, BND4 и PARAM-таблицы.

Смещения полей вычисляются из codegen/param_data.rs (libeldenring), где
структуры объявлены как #[repr(C)], поэтому раскладка совпадает с C.
"""
import re
import struct
from pathlib import Path

from Crypto.Cipher import AES

# Публичный ключ regulation.bin Elden Ring (используется всеми редакторами параметров).
REGULATION_KEY = bytes.fromhex(
    "99BFFC366A6BC8C6F5827D093602D676C42892A01C207FB024D3AF4E493FEF99"
)

PRIMITIVES = {"u8": (1, "B"), "i8": (1, "b"), "u16": (2, "H"), "i16": (2, "h"),
              "u32": (4, "I"), "i32": (4, "i"), "f32": (4, "f"), "u64": (8, "Q"), "i64": (8, "q")}


def decrypt_regulation(raw):
    iv, body = raw[:16], raw[16:]
    body = body[: len(body) - len(body) % 16]
    return AES.new(REGULATION_KEY, AES.MODE_CBC, iv).decrypt(body)


def dcx_decompress_any(buf, oodle):
    assert buf[:4] == b"DCX\0", f"not DCX: {buf[:4]!r}"
    unc, comp = struct.unpack_from(">II", buf, 0x1C)
    algo = buf[0x28:0x2C]
    data = buf[0x4C:0x4C + comp]
    if algo == b"KRAK":
        return oodle.decompress(data, unc)
    if algo == b"ZSTD":
        from compression import zstd
        return zstd.decompress(data)
    if algo == b"DFLT":
        import zlib
        return zlib.decompress(data)
    raise RuntimeError(f"unsupported DCX type {algo!r}")


def struct_layouts(param_data_rs):
    """Возвращает {StructName: {field_name: (offset, fmt)}} для repr(C) структур."""
    text = Path(param_data_rs).read_text(encoding="utf-8")
    layouts = {}
    for m in re.finditer(r"pub struct (\w+) \{(.*?)\n\}", text, re.S):
        name, body = m.group(1), m.group(2)
        off, fields, ok = 0, {}, True
        for fm in re.finditer(r"pub (\w+): (\[?\w+(?:; \d+\])?)", body):
            fname, ftype = fm.group(1), fm.group(2)
            arr = re.fullmatch(r"\[(\w+); (\d+)\]", ftype)
            base, count = (arr.group(1), int(arr.group(2))) if arr else (ftype, 1)
            if base not in PRIMITIVES:
                ok = False
                break
            size, fmt = PRIMITIVES[base]
            off = (off + size - 1) // size * size
            fields[fname] = (off, fmt)
            off += size * count
        if ok:
            layouts[name] = fields
    return layouts


def read_param(buf):
    """Возвращает {row_id: row_bytes_view_offset} и сам буфер."""
    row_count = struct.unpack_from("<H", buf, 0x0A)[0]
    fmt2d = buf[0x2D]
    rows = {}
    if fmt2d & 0x04:  # LongDataOffset
        start = 0x40
        for i in range(row_count):
            rid, _pad, data_off, _name_off = struct.unpack_from("<iiqq", buf, start + i * 24)
            rows[rid] = data_off
    else:
        start = 0x30
        for i in range(row_count):
            rid, data_off, _name_off = struct.unpack_from("<iII", buf, start + i * 12)
            rows[rid] = data_off
    return rows


class ParamTable:
    def __init__(self, buf, layout):
        self.buf, self.layout = buf, layout
        self.rows = read_param(buf)

    def get(self, row_id, field):
        off = self.rows.get(row_id)
        if off is None:
            return None
        foff, fmt = self.layout[field]
        return struct.unpack_from("<" + fmt, self.buf, off + foff)[0]


def load_params(game_dir, oodle, read_bnd4, param_data_rs, wanted):
    raw = (Path(game_dir) / "regulation.bin").read_bytes()
    dec = decrypt_regulation(raw)
    bnd = read_bnd4(dcx_decompress_any(dec, oodle))
    layouts = struct_layouts(param_data_rs)
    tables = {}
    for file_name, struct_name in wanted.items():
        data = bnd.get(file_name)
        if data is None:
            raise RuntimeError(f"{file_name} not in regulation; have {sorted(bnd)[:10]}...")
        tables[struct_name] = ParamTable(data, layouts[struct_name])
    return tables
