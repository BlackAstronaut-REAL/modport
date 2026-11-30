#!/usr/bin/env bash
set -x
BIN=$PWD/modport/rust/target/release/mojmodelbridge
mkdir -p results
cp build.log results/ 2>/dev/null
git -C modport log --oneline -1 > results/modport-head.txt
port() {
  name=$1; shift
  out=$PWD/out/$name
  ( time timeout 1500 "$BIN" port-neoforge "$out" "$@" ) > results/$name-port.log 2>&1
  echo "exit $?" >> results/$name-port.log
  if [ -d "$out" ]; then
    ( cd "$out" && chmod +x gradlew && timeout 2400 ./gradlew build --no-daemon -q ) > results/$name-gradle.log 2>&1
    echo "exit $?" >> results/$name-gradle.log
    mkdir -p results/$name
    ( cd "$out" && find . -path ./build -prune -o -path ./.gradle -prune -o -type f \( -name '*.java' -o -name '*.json' -o -name '*.toml' -o -name '*.gradle' -o -name '*.properties' -o -name '*.txt' -o -name '*.mcmeta' \) -print | while read f; do mkdir -p "$OLDPWD/results/$name/$(dirname "$f")"; cp "$f" "$OLDPWD/results/$name/$f"; done )
    ( cd "$out" && find . -path ./build -prune -o -type f -print | sort > "$OLDPWD/results/$name/ALLFILES.txt" )
  fi
}
port li-compiled "ex/1.12.2/Lost Infinity/Compiled/lostinfinity-1.16.4"
port li-decompiled "ex/1.12.2/Lost Infinity/Decompiled/lostinfinity-1.16.4.jar_Decompiler.com"
port orespawn-compiled "ex/1.7.10/OreSpawn/Compiled/orespawn-1.7.10-20.3"
port li-both "ex/1.12.2/Lost Infinity/Compiled/lostinfinity-1.16.4" "ex/1.12.2/Lost Infinity/Decompiled/lostinfinity-1.16.4.jar_Decompiler.com"
