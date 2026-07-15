#!/bin/bash
# LEGACY MAKE ISO SCRIPT
# Archived during M10.1
# Use `nov iso` instead.

mkdir -p iso/boot/grub
cp target/x86_64-unknown-none/release/novos iso/boot/NOVOS.ELF
cp src/boot/grub.cfg iso/boot/grub/grub.cfg
grub-mkrescue -o novos.iso iso
