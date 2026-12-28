package com.ricemath.thinfilm.kotlin

import com.ricemath.thinfilm.Thinfilm
import java.io.File
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.lang.reflect.Modifier
import kotlin.math.abs

private const val KOTLIN_DIR = "kotlin/src/main/kotlin/com/ricemath/thinfilm/kotlin"
private const val HEADER_DIR = "capi/include"
private const val REPLAY_DATA = "tests/data/uncertain_reference.tsv"
private const val PAGE_FILE = "kotlin/README.md"
private const val SKIP_FILE = "kotlin/not-in-this-package.tsv"

/** A test failure. */
class TestFailure(message: String) : RuntimeException(message)

private fun check(ok: Boolean, what: () -> String) {
    if (!ok) throw TestFailure(what())
}

private fun camel(snake: String): String {
    val words = snake.split("_")
    return words[0] + words.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private val utilities = mapOf(
    "version" to "version", "error_kind" to "errorKind", "error_kind_name" to "errorKindName",
)

/** The Java method name that wraps a C function (the name without the prefix). */
internal fun javaName(symbol: String): String {
    utilities[symbol]?.let { return it }
    val propagate = symbol.endsWith("_propagate") || symbol.endsWith("_propagate_f32")
    val base = symbol.replace(Regex("(_f32)?(_u|_propagate(_f32)?)?$"), "")
    return camel(base) + if (propagate) "Propagate" else ""
}

/** The C function names declared in header text. */
internal fun declared(header: String): List<String> =
    Regex("""(?:int32_t|const char \*)\s*rm_thinfilm_(\w+)\(""").findAll(header)
        .map { it.groupValues[1] }.toList()

/** Return the C functions with no call in the wrapper text and no line in the skip list. */
internal fun uncovered(symbols: List<String>, wrapper: String, skipped: Set<String>): List<String> {
    val calls = Regex("""J\.(\w+)\(""").findAll(wrapper).map { it.groupValues[1] }.toSet()
    return symbols.filter { javaName(it) !in calls && it !in skipped }
}

private fun wrapperText(): String =
    File(KOTLIN_DIR).listFiles { f -> f.name.endsWith(".kt") }!!.sortedBy { it.name }
        .joinToString("\n") { it.readText() }

private fun skipList(): Set<String> =
    File(SKIP_FILE).readLines().filter { it.isNotBlank() && !it.startsWith("#") }
        .map { it.substringBefore('\t') }.toSet()

private fun coverage() {
    val symbols = File(HEADER_DIR).listFiles { f -> f.name.endsWith(".h") }!!
        .sortedBy { it.name }.flatMap { declared(it.readText()) }
    check(symbols.isNotEmpty()) { "no function found in the C headers" }
    val wrapper = wrapperText()
    val missing = uncovered(symbols, wrapper, skipList())
    check(missing.isEmpty()) { "no Kotlin call and no line in $SKIP_FILE for: $missing" }
    val fake = uncovered(symbols + "no_such_function_zz", wrapper, skipList())
    check(fake == listOf("no_such_function_zz")) { "the coverage check did not name a new function" }
    println("coverage ok: ${symbols.size} C functions, ${skipList().size} in the skip list")
}

private val api: Class<*> = Class.forName("com.ricemath.thinfilm.kotlin.ThinfilmApi")

private fun plainType(type: Class<*>) = type == Int::class.javaPrimitiveType ||
    type == Long::class.javaPrimitiveType || type == Double::class.javaPrimitiveType ||
    type == Thinfilm.Complex::class.java || type == Thinfilm.Layer::class.java

private fun find(name: String, measured: Boolean): Method =
    api.methods.firstOrNull { m ->
        m.name == name && Modifier.isStatic(m.modifiers) &&
            m.returnType.simpleName.startsWith("UncertainResult") == measured &&
            m.parameterTypes.all { measured || plainType(it) }
    } ?: throw TestFailure("no method $name")

private fun close(a: Double, b: Double, tolerance: Double) = abs(a - b) <= tolerance * (1.0 + abs(b))

private fun numbers(text: String) = text.split(";").map { it.toDouble() }.toDoubleArray()

private fun component(plain: Any?, index: Int): Double = when (plain) {
    is Double -> plain
    is DoubleArray -> plain[index]
    is Thinfilm.Complex -> if (index == 0) plain.re() else plain.im()
    else -> (plain!!.javaClass.getMethod("toDoubleArray").invoke(plain) as DoubleArray)[index]
}

private fun invoke(method: Method, args: Array<Any?>): Any? = try {
    method.invoke(null, *args)
} catch (error: InvocationTargetException) {
    throw error.cause ?: error
}

private fun replay() {
    val rows = File(REPLAY_DATA).readLines().filter { it.isNotBlank() && !it.startsWith("#") }
    var replayed = 0
    var skipped = 0
    val seen = mutableSetOf<String>()
    for (row in rows) {
        val f = row.split("\t")
        if (f[5].toDouble() != 0.0) { skipped++; continue }
        val name = camel(f[0])
        val comp = f[1].toInt()
        val pol = if (f[2] == "P") P else S
        val values = numbers(f[3]); val spread = numbers(f[4]); val gradient = numbers(f[6])
        val plain = find(name, false)
        val unc = find(name, true)
        val types = plain.parameterTypes
        val plainArgs = arrayOfNulls<Any>(types.size)
        val measuredArgs = arrayOfNulls<Any>(types.size)
        var at = 0
        for (i in types.indices) {
            val type = types[i]
            val last = i == types.size - 1
            when {
                type == Int::class.javaPrimitiveType -> { plainArgs[i] = pol; measuredArgs[i] = pol }
                type == Long::class.javaPrimitiveType -> { plainArgs[i] = 4L; measuredArgs[i] = 4L }
                type == Double::class.javaPrimitiveType && last && name == "filmExtremumWavelength" ->
                    { plainArgs[i] = 4.0; measuredArgs[i] = 4.0 }
                type == Double::class.javaPrimitiveType -> {
                    plainArgs[i] = values[at]; measuredArgs[i] = Measured(values[at], spread[at]); at++
                }
                type == Thinfilm.Complex::class.java -> {
                    plainArgs[i] = Complex(values[at], values[at + 1])
                    measuredArgs[i] = MeasuredComplex(
                        Measured(values[at], spread[at]), Measured(values[at + 1], spread[at + 1]))
                    at += 2
                }
                else -> {
                    val index = Complex(values[at], values[at + 1])
                    plainArgs[i] = Layer(index, values[at + 2])
                    measuredArgs[i] = MeasuredLayer(
                        MeasuredComplex(Measured(values[at], spread[at]),
                            Measured(values[at + 1], spread[at + 1])),
                        Measured(values[at + 2], spread[at + 2]))
                    at += 3
                }
            }
        }
        check(at == values.size) { "${f[0]}: used $at of ${values.size} values" }
        val result = invoke(unc, measuredArgs)
        val one = if (result is Array<*>) result[comp] as UncertainResult else result as UncertainResult
        val what = "${f[0]} ${f[1]} ${f[2]}"
        val expected = component(invoke(plain, plainArgs), comp)
        check(one.value().toRawBits() == expected.toRawBits()) { "$what value" }
        check(close(one.stdDev(), f[7].toDouble(), 1e-9)) { "$what stdDev ${one.stdDev()}" }
        val g = one.gradient()
        check(g.size == gradient.size) { "$what gradient length" }
        for (i in g.indices) check(close(g[i], gradient[i], 1e-9)) { "$what gradient $i" }
        seen += name
        replayed++
    }
    check(replayed >= 70 && replayed + skipped == rows.size) { "replayed $replayed" }
    val names = Regex("""(?m)^fun (\w+)\(""").findAll(wrapperText()).map { it.groupValues[1] }.toSortedSet()
    val without = names.filter { it !in seen && !it.endsWith("Propagate") }
    println("no replay data (the reference file has no row for the function): ${without.joinToString(", ")}")
    println("float: the reference file has double rows only, so no float replay")
    println("replay ok: $replayed rows, $skipped correlated rows skipped")
}

private fun errors() {
    val bad = try { brewsterAngle(-1.0, 1.5); null } catch (e: ThinfilmException) { e }
    check(bad != null && bad.kind().name == "INVALID_INPUT" && bad.field() == "incident") { "plain error: $bad" }
    val std = try { Measured(1.0, -1.0); null } catch (e: ThinfilmException) { e }
    check(std != null && std.kind().name == "BAD_STD_DEV") { "negative deviation: $std" }
    val r = interfaceReflectance(incident = Complex(1.0, 0.0), transmitted = Complex(1.5, 0.0), tangentialIndex = 0.0)
    check(close(r, 0.04, 1e-12)) { "default polarization: $r" }
    val u = brewsterAngle(Measured(1.0, 0.001), Measured(1.5, 0.001))
    check(u.available && close(u.stdDev(), 0.0005547001962252291, 1e-9)) { "measured call: $u" }
    val e = ellipsometricAngles(Complex(0.2, 0.1), Complex(-0.3, 0.2))
    check(e.psi > 0.0 && e.delta > -Math.PI && e.delta <= Math.PI) { "named result fields: $e" }
    println("errors ok")
}

private fun page() {
    val page = File(PAGE_FILE).readText()
    check("<!-- package: in preparation -->" !in page) { "the page says the package is in preparation" }
    for (word in listOf("Maven Central", "Packagist", "NuGet")) check(word !in page) { "the page names $word" }
    val heads = Regex("(?m)^### (\\w+)$").findAll(page).map { it.groupValues[1] }.toList()
    check(heads.isNotEmpty()) { "the page has no function section" }
    val names = Regex("""(?m)^fun (\w+)\(""").findAll(wrapperText()).map { it.groupValues[1] }.toSet()
    for (h in heads) check(h in names) { "the page documents $h, the wrapper has no such function" }
    for (h in heads) check("| `$h` |" in page) { "the table of the page has no line for $h" }
    println("page ok: ${heads.size} functions")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw TestFailure("usage: TestMain coverage|replay|errors|page")
    }
}
