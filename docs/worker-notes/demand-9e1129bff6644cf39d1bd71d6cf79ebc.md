# Worker notes: MATOPT-JAVA-2
- Plan: Native.java loader reads native/<os>-<arch>/<file> from the jar into a private temp folder; java/pom.xml; maven.yml; gate step builds a jar and replays from it; README.
- Gate checks pins on every workflow already (tools/gate.sh), so maven.yml gets pinned actions only.
