python3 -I - <<'PYTHON'
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ns = {"m": "http://maven.apache.org/POM/4.0.0"}
pom = ET.parse("java/pom.xml").getroot()


def text(path):
    node = pom.find(path, ns)
    return (node.text or "").strip() if node is not None else ""


for path in ("m:groupId", "m:artifactId", "m:version", "m:name", "m:description", "m:url",
             "m:licenses/m:license/m:name", "m:developers/m:developer/m:name", "m:scm/m:url",
             "m:scm/m:connection", "m:scm/m:developerConnection"):
    if not text(path):
        sys.exit("gate: ERROR: java/pom.xml lacks " + path)
if len(pom.findall("m:licenses/m:license", ns)) != 2 or pom.find("m:dependencies", ns) is not None:
    sys.exit("gate: ERROR: java/pom.xml needs both licences and no dependency")
cargo = re.search(r'^version = "([^"]*)"', Path("Cargo.toml").read_text(), re.M).group(1)
if text("m:version") != cargo:
    sys.exit("gate: ERROR: java/pom.xml version is not the Cargo.toml version " + cargo)
workflow = Path(".github/workflows/maven.yml").read_text()
uses = [line for line in workflow.splitlines() if line.strip().lstrip("- ").startswith("uses:")]
if not uses or any("ricemath/" in line for line in uses):
    sys.exit("gate: ERROR: maven.yml uses a workflow of another repository")
if "tags: ['v*']" not in workflow or "environment: maven-central" not in workflow:
    sys.exit("gate: ERROR: maven.yml must publish on v* tags from maven-central")
PYTHON
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) platform=linux-x86_64 ;;
  Linux-aarch64) platform=linux-aarch64 ;;
  *) platform= ;;
esac
if [ -n "$platform" ]; then
  rm -rf target/java/jar-stage target/java/jar-test
  mkdir -p "target/java/jar-stage/native/$platform" target/java/jar-test
  cp target/release/libricemath_thinfilm_capi.so "target/java/jar-stage/native/$platform/"
  jar --create --file target/java/ricemath-thinfilm.jar -C target/java/classes com -C target/java/jar-stage native
  javac --release 22 -cp target/java/ricemath-thinfilm.jar -d target/java/jar-test java/src/test/java/com/ricemath/thinfilm/BindingTest.java
  env -u RICEMATH_THINFILM_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -Djava.library.path=/nonexistent -cp target/java/ricemath-thinfilm.jar:target/java/jar-test com.ricemath.thinfilm.BindingTest target/java/fixture_results.tsv
fi
