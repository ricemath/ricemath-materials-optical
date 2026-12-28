import Foundation
import RiceMathMaterialsOptical

@main
enum ExampleMain {
    static func main() {
        do {
            guard let silica = try RiceMathMaterialsOptical.find("fused_silica") else {
                print("fused_silica is absent")
                return
            }
            let index = try RiceMathMaterialsOptical.refractiveIndex(silica, 0.5876)
            let line = String(
                format: "n(0.5876 um) = %.6f",
                locale: Locale(identifier: "en_US_POSIX"),
                index)
            print(line)
        } catch {
            print("example failed")
            return
        }
        do {
            _ = try RiceMathMaterialsOptical.photonEnergyEv(-1.0)
            print("expected an error")
        } catch let error as OpticalError {
            let name = RiceMathMaterialsOptical.errorKindName(error.code)
            print("\(name): \(error.field): \(error.reason)")
        } catch {
            print("unexpected error")
        }
        do {
            let sample = Measured<Double>(value: 0.8, stdDev: 0.0001)
            let result = try RiceMathMaterialsOptical.photonEnergyEv(sample)
            let out = result.outputs[0]
            let head = String(
                format: "E(0.8 um) = %.6f eV, stdDev = %.6e, note = %d ",
                locale: Locale(identifier: "en_US_POSIX"),
                out.value, out.stdDev, out.note)
            print(head + out.noteText)
        } catch {
            print("measured call failed")
        }
    }
}
