# stress_test.ps1

Write-Host "Building NovOS..."
cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Error "Build failed"
    exit 1
}

Write-Host "Generating ISO..."
python tools\rebuild_iso.py

Write-Host "Powering off VM if running..."
& "C:\Program Files\Oracle\VirtualBox\VBoxManage.exe" controlvm "NovOS_Dev" poweroff 2>$null
Start-Sleep -Seconds 2

Write-Host "Starting VM..."
& "C:\Program Files\Oracle\VirtualBox\VBoxManage.exe" startvm "NovOS_Dev" --type headless
Start-Sleep -Seconds 8

Write-Host "Sending 'stress' command to terminal..."
# 's' (1f), 't' (14), 'r' (13), 'e' (12), 's' (1f), 's' (1f), ENTER (1c)
& "C:\Program Files\Oracle\VirtualBox\VBoxManage.exe" controlvm "NovOS_Dev" keyboardputscancode 1f 9f 14 94 13 93 12 92 1f 9f 1f 9f 1c 9c

Write-Host "Starting 2-minute stress test (Keyboard + Mouse)..."
$endTime = (Get-Date).AddMinutes(2)
$dx = 5
$dy = 5

while ((Get-Date) -lt $endTime) {
    # Move mouse
    & "C:\Program Files\Oracle\VirtualBox\VBoxManage.exe" controlvm "NovOS_Dev" mouseput $dx $dy 0
    $dx = -$dx
    $dy = -$dy

    # Mash random keys
    # 'a' = 1E, 'b' = 30, 'c' = 2E
    & "C:\Program Files\Oracle\VirtualBox\VBoxManage.exe" controlvm "NovOS_Dev" keyboardputscancode 1e 9e 30 b0 2e ae

    Start-Sleep -Milliseconds 50
}

Write-Host "Stress test complete. Powering off VM..."
& "C:\Program Files\Oracle\VirtualBox\VBoxManage.exe" controlvm "NovOS_Dev" poweroff

Write-Host "Test complete! Check novos_serial.log for K and M markers and absence of panics."
