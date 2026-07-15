import pycdlib
import os
import shutil

if not os.path.exists('novos.iso.bak'):
    shutil.copy('novos.iso', 'novos.iso.bak')

iso = pycdlib.PyCdlib()
iso.open('novos.iso.bak')

# Remove the old kernel
iso.rm_file(iso_path='/boot/novos.elf;1')

# Add the new kernel
iso.add_file('target/x86_64-unknown-none/release/novos', iso_path='/boot/NOVOS.ELF;1', rr_name='novos.elf')

# Save the new ISO
iso.write('novos.iso')
iso.close()
print("ISO successfully rebuilt with pycdlib!")
