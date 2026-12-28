import XCTest
import RiceMathMaterialsOptical

final class ErrorTests: XCTestCase {
    func testNegativeWavelengthThrowsInvalidInput() {
        XCTAssertThrowsError(try RiceMathMaterialsOptical.photonEnergyEv(-1.0)) { error in
            guard let optical = error as? OpticalError else {
                return XCTFail("the error is not OpticalError")
            }
            XCTAssertEqual(optical.kind, .invalidInput)
            XCTAssertEqual(optical.field, "lambda_um")
            XCTAssertFalse(optical.reason.isEmpty)
            XCTAssertEqual(
                RiceMathMaterialsOptical.errorKindName(optical.code),
                "invalid_input")
        }
    }

    func testUnknownMaterialIsNil() throws {
        let found = try RiceMathMaterialsOptical.find("no-such-material")
        XCTAssertNil(found)
    }

    func testFloatOverloadAgreesWithDouble() throws {
        let wide = try RiceMathMaterialsOptical.photonEnergyEv(0.8)
        let narrow = try RiceMathMaterialsOptical.photonEnergyEv(Float(0.8))
        XCTAssertEqual(narrow, Float(wide), accuracy: 1e-5)
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(RiceMathMaterialsOptical.version().isEmpty)
    }
}
