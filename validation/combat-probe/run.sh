#!/usr/bin/env bash
set -u
cd "$(dirname "$0")"
: "${JAVA:?a JDK 21 java}" "${SERVER_JAR:?the pinned server jar}" "${HARNESS:?the harness directory of a checkout, with node_modules}" "${NODE:=node}"
rm -rf srv && mkdir -p srv/world/datapacks && cp -r dp srv/world/datapacks/cs && cp server.properties srv/ && echo eula=true > srv/eula.txt
cp "$SERVER_JAR" srv/server.jar; sha256sum srv/server.jar
cd srv && : > cmds.txt
mkfifo in.pipe
tail -n0 -F cmds.txt > in.pipe 2>/dev/null & TPID=$!
"$JAVA" -Xmx2G -jar server.jar nogui < in.pipe > srv.out 2>&1 & JPID=$!
for i in $(seq 1 120); do grep -q 'Done (' logs/latest.log 2>/dev/null && break; sleep 1; done
grep -E 'Done \(|ERROR|Couldn|Failed' logs/latest.log | head -20
SRV=$PWD OUT=$PWD/../result.json HARNESS="$HARNESS" timeout 120 "$NODE" ../probe.mjs 2>&1 | tail -20
sleep 2
kill $JPID $TPID 2>/dev/null; wait 2>/dev/null
cat ../result.json
