# Worker notes: MATOPT-JAVA-2
- Plan: Native.java loader reads native/<os>-<arch>/<file> from the jar into a private temp folder; java/pom.xml; maven.yml; gate step builds a jar and replays from it; README.
- Gate checks pins on every workflow already (tools/gate.sh), so maven.yml gets pinned actions only.
- 2026-12-23T01:59:10Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: .github/workflows/maven.yml, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-9e1129bff6644cf39d1bd71d6cf79ebc.md, java/README.md, java/check_pom.py, java/ci/install-jdk.sh, java/gate.sh, java/pom.xml, java/src/main/java/com/ricemath/materialsoptical/Native.java, java/src/test/java/com/ricemath/materialsoptical/LoaderTest.java.
