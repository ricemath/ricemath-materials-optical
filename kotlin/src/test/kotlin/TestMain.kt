import com.ricemath.materialsoptical.kotlin.MaterialsOptical
import com.ricemath.materialsoptical.kotlin.Measured
import com.ricemath.materialsoptical.kotlin.OpticalException
import com.ricemath.materialsoptical.kotlin.UncertainResult
import com.ricemath.materialsoptical.kotlin.UncertaintyException
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max

private const val WRAPPERS = "kotlin/src/main/kotlin/com/ricemath/materialsoptical/kotlin"
private val HEADERS = listOf(
    "capi/include/ricemath_materialsoptical.h",
    "capi/include/ricemath_materials_optical_uncertain.h",
)

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun close(expected: Double, actual: Double, tolerance: Double, name: String) {
    val limit = max(1e-13, tolerance * abs(expected))
    check(abs(expected - actual) <= limit, "$name: expected $expected got $actual")
}

/** Read the function names of the C headers when the test runs. */
private fun headerNames(): Set<String> {
    val pattern = Regex("^\\S[^()\\n]*?\\b(rm_\\w+)\\(", RegexOption.MULTILINE)
    return HEADERS.flatMap { h ->
        pattern.findAll(Files.readString(Path.of(h))).map { it.groupValues[1] }.toList()
    }.toSet()
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no function name was found in the C headers")
    val wrapped = Files.list(Path.of(WRAPPERS)).use { files ->
        files.filter { it.toString().endsWith(".kt") }.toList()
    }.joinToString("\n") { Files.readString(it) }
    val called = Regex("rm_\\w+").findAll(wrapped).map { it.value }.toSet()
    val reasons = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() }.associate { line ->
            val cells = line.split("\t")
            check(cells.size == 2 && cells[1].isNotBlank(), "tsv line has no reason: $line")
            cells[0] to cells[1]
        }
    val missing = names.filter { it !in called && it !in reasons }.sorted()
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv: $missing")
    val stale = reasons.keys.filter { it !in names }
    check(stale.isEmpty(), "tsv names a function that the headers do not have: $stale")
    println("coverage passed: ${names.size - reasons.size} wrapped, ${reasons.size} with a reason")
}

private fun call(function: String, m: List<Measured>): UncertainResult? = when (function) {
    "photon_energy_ev_u" -> MaterialsOptical.photonEnergyEv(m[0])
    "wavelength_um_u" -> MaterialsOptical.wavelengthUm(m[0])
    "wavenumber_per_cm_u" -> MaterialsOptical.wavenumberPerCm(m[0])
    "frequency_thz_u" -> MaterialsOptical.frequencyThz(m[0])
    "absorption_coefficient_u" -> MaterialsOptical.absorptionCoefficient(m[0], m[1])
    "extinction_coefficient_u" -> MaterialsOptical.extinctionCoefficient(m[0], m[1])
    "permittivity_from_nk_u" -> MaterialsOptical.permittivityFromNk(m[0], m[1])
    "nk_from_permittivity_u" -> MaterialsOptical.nkFromPermittivity(m[0], m[1])
    "group_index_u" -> MaterialsOptical.groupIndex(m[0], m[1], m[2])
    "abbe_number_u" -> MaterialsOptical.abbeNumber(m[0], m[1], m[2])
    else -> null
}

private fun replay(table: String) {
    var replayed = 0
    val without = sortedSetOf<String>()
    for (line in Files.readAllLines(Path.of(table))) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val f = line.split("\t")
        if (f[1] != "0") continue
        val args = f[2].split(",").map { it.toDouble() }
        val sd = f[3].split(",").map { it.toDouble() }
        val result = call(f[0], args.indices.map { Measured(args[it], sd[it]) })
        if (result == null) {
            without.add(f[0])
            continue
        }
        val out = result[f[4].toInt()]
        val tol = f[8].toDouble()
        check(out.available, "${f[0]} available")
        close(f[5].toDouble(), out.value, tol, "${f[0]} value")
        close(f[7].toDouble(), out.stdDev, tol, "${f[0]} stdDev")
        val gradient = f[6].split(",").map { it.toDouble() }
        check(out.gradient.size == gradient.size, "${f[0]} gradient length")
        gradient.indices.forEach { close(gradient[it], out.gradient[it], tol, "${f[0]} gradient $it") }
        replayed++
    }
    check(replayed >= 10, "rows replayed: $replayed")
    println("replay passed $replayed rows in double")
    println("no float replay: the table has only double rows, and the Java package has no float form")
    without.forEach { println("no replay data in the Kotlin replay: $it (the Kotlin test has no call for it)") }
}

private fun errors() {
    val error = try {
        MaterialsOptical.photonEnergyEv(-1.0)
        null
    } catch (e: OpticalException) {
        e
    }
    check(error != null, "photonEnergyEv(-1.0) must throw")
    check(error!!.kind == OpticalException.Kind.INVALID_INPUT, "kind: ${error.kind}")
    check(error.field == "lambda_um", "field: ${error.field}")
    check(MaterialsOptical.photonEnergyEv(0.8) > 0.0, "the process goes on after an error")
    val bad = try {
        Measured(1.0, -1.0)
        null
    } catch (e: UncertaintyException) {
        e
    }
    check(bad != null, "a negative standard deviation must throw")
    val exact = MaterialsOptical.photonEnergyEv(Measured.exact(0.8))
    check(exact[0].stdDev == 0.0, "an exact input has stdDev 0")
    check(exact[0].value == MaterialsOptical.photonEnergyEv(0.8), "same bits as the plain call")
    println("errors passed")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->"), "the page still says in preparation")
    check(text.contains("<!-- functions:begin -->") && text.contains("<!-- functions:end -->"), "no markers")
    check(text.contains("```kotlin") && text.contains("```text"), "no example or output")
    val wrapped = Files.readString(Path.of("$WRAPPERS/MaterialsOptical.kt"))
    val names = Regex("^    fun (\\w+)\\(", RegexOption.MULTILINE).findAll(wrapped)
        .map { it.groupValues[1] }.toSet()
    check(names.isNotEmpty(), "no wrapper function found")
    val missing = names.filter { !text.contains("| `$it` |") }
    check(missing.isEmpty(), "functions with no line in the table: $missing")
    println("page passed: ${names.size} table lines")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay(args.getOrElse(1) { "tests/data/uncertain_reference.tsv" })
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
