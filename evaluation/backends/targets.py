"""Exercise the reviewed portable.jaba addition on emulated processors.
The specimen is a freestanding leaf function. No Android system calls,
loader, device peripherals or operating system are provided here."""

from pathlib import Path
import random
import sys
from elftools.elf.elffile import ELFFile
import unicorn as uc
from unicorn import arm_const as arm, arm64_const as a64

base = Path(sys.argv[1])
start, end, stack, storage = 0x10000, 0x11000, 0x28000, 0x30000
samples = [(0, 0), (12, 15), (-20, 12), (-1, -1), ((1 << 63) - 1, 1), (-(1 << 63), -1)]
rng = random.Random(591)
samples.extend(
    (rng.randrange(-(2**63), 2**63), rng.randrange(-(2**63), 2**63))
    for _ in range(1000)
)

for target in ("android", "embedded"):
    with (base / (target + ".o")).open("rb") as inp:
        elf = ELFFile(inp)
        assert elf.little_endian
        assert elf["e_machine"] == ("EM_AARCH64" if target == "android" else "EM_ARM")
        (sym,) = elf.get_section_by_name(".symtab").get_symbol_by_name("kernel")
        assert sym["st_value"] in (0, 1)
        assert all(
            s.name not in {".rela.text", ".rel.text"} for s in elf.iter_sections()
        )
        code = elf.get_section(sym["st_shndx"]).data()[: sym["st_size"]]
    m = (
        uc.Uc(uc.UC_ARCH_ARM64, uc.UC_MODE_ARM)
        if target == "android"
        else uc.Uc(uc.UC_ARCH_ARM, uc.UC_MODE_THUMB | uc.UC_MODE_MCLASS)
    )
    m.mem_map(start, 8192)
    m.mem_write(start, code)
    m.mem_protect(start, 8192, uc.UC_PROT_READ | uc.UC_PROT_EXEC)
    m.mem_map(0x20000, 0x20000, uc.UC_PROT_READ | uc.UC_PROT_WRITE)
    for a, b in samples:
        x, y = a % (2**64), b % (2**64)
        if target == "android":
            registers = {
                a64.UC_ARM64_REG_X0: x,
                a64.UC_ARM64_REG_X1: y,
                a64.UC_ARM64_REG_X2: storage,
                a64.UC_ARM64_REG_SP: stack,
                a64.UC_ARM64_REG_LR: end,
            }
            pc, status = a64.UC_ARM64_REG_PC, a64.UC_ARM64_REG_W0
        else:
            registers = {
                arm.UC_ARM_REG_R0: x & 0xFFFFFFFF,
                arm.UC_ARM_REG_R1: x >> 32,
                arm.UC_ARM_REG_R2: y & 0xFFFFFFFF,
                arm.UC_ARM_REG_R3: y >> 32,
                arm.UC_ARM_REG_SP: stack,
                arm.UC_ARM_REG_LR: end | 1,
            }
            m.mem_write(stack, storage.to_bytes(4, "little"))
            pc, status = arm.UC_ARM_REG_PC, arm.UC_ARM_REG_R0
        for reg, value in registers.items():
            m.reg_write(reg, value)
        m.mem_write(storage, (37).to_bytes(8, "little"))
        m.emu_start(start + sym["st_value"], end, count=100)
        assert m.reg_read(pc) == end
        n = int.from_bytes(m.mem_read(storage, 8), "little", signed=True)
        expected = (0, a + b) if -(1 << 63) <= a + b < 1 << 63 else (5001, 37)
        assert (m.reg_read(status), n) == expected, (target, a, b, expected, n)
    print(target, len(code), "text bytes", len(samples), "checked additions passed")
