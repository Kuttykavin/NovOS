# LEGACY RUN SCRIPT
# Archived during M10.1 (Build System Stabilization)
# Use `nov run` instead.

echo "Launching QEMU..."
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -kernel target\x86_64-unknown-none\release\novos -serial stdio
