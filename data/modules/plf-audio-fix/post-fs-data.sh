#!/system/bin/sh
# Reduce the hiss after playback ends (default tf-fw-tool module).
# AudioFlinger keeps the output open, sending silence, for ro.audio.flinger_standbytime_ms (default 3000) after
# the last sound; meanwhile the ES8316 driver keeps the speaker amp (spk-con GPIO) on, so the noise floor is audible.
# A shorter standby makes the HAL close the PCM sooner and the amp turn off. Too short may clip starts or pop.
# Config file (defaults if missing): /data/adb/plf/audio-fix.conf
#   STANDBY_MS=300
STANDBY_MS=300
CONF=/data/adb/plf/audio-fix.conf
[ -f $CONF ] && . $CONF
case "$STANDBY_MS" in
  ''|*[!0-9]*) STANDBY_MS=300 ;;
esac
# post-fs-data runs before audioserver, so this applies from the start
resetprop -n ro.audio.flinger_standbytime_ms "$STANDBY_MS"
echo "plf-audio-fix: ro.audio.flinger_standbytime_ms=$STANDBY_MS" > /dev/kmsg
