// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.materialsoptical.kotlin

import com.ricemath.materialsoptical.MaterialsOptical as J
import com.ricemath.materialsoptical.PropagationResult

/** A number and its standard deviation. */
typealias Measured = com.ricemath.materialsoptical.Measured

/** The note of a result: its `kind` and the `input` that it is about. */
typealias Warning = com.ricemath.materialsoptical.Warning

/** The error that the C library reports. */
typealias OpticalException = com.ricemath.materialsoptical.OpticalException

/** The error of a call with a standard deviation. */
typealias UncertaintyException = com.ricemath.materialsoptical.UncertaintyException

/** A complex number with double precision. */
typealias Complex = J.Complex

/** A complex number with single precision. */
typealias Complex32 = J.Complex32

/** An index with its first two derivatives. */
typealias Derivatives = J.Derivatives

/** An index with its first two derivatives, single precision. */
typealias Derivatives32 = J.Derivatives32

/** A parsed formula record. */
typealias FormulaEntry = J.FormulaEntry

/** A parsed formula record, single precision. */
typealias FormulaEntry32 = J.FormulaEntry32

/** A material record. */
typealias Material = J.Material

/**
 * One output of a call with a standard deviation.
 *
 * @property value the nominal value (NaN when [available] is false)
 * @property stdDev the standard deviation in the unit of the value
 * @property gradient the partial derivative for each input
 * @property note the note of the output, or null
 * @property available false when no finite standard deviation exists
 */
data class UncertainValue(
    val value: Double,
    val stdDev: Double,
    val gradient: DoubleArray,
    val note: Warning?,
    val available: Boolean,
)

/**
 * The result of a call with a standard deviation.
 *
 * @property outputs the outputs in the order of the C function
 * @property warnings the notes of all outputs
 */
data class UncertainResult(val outputs: List<UncertainValue>, val warnings: List<Warning>) {
    /** Returns the output at [index]. */
    operator fun get(index: Int): UncertainValue = outputs[index]
}

/** Copy a Java result into field names. */
internal fun PropagationResult.toKotlin(): UncertainResult =
    UncertainResult(
        outputs().map {
            if (it.isAvailable) {
                UncertainValue(it.value(), it.stdDev(), it.gradient(), it.warning(), true)
            } else {
                UncertainValue(Double.NaN, Double.NaN, DoubleArray(0), it.warning(), false)
            }
        },
        warnings(),
    )
