import Foundation
import XCTest
import RiceMathMaterialsOptical

final class Bag: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: [Double] = []

    func add(_ value: Double) {
        lock.lock()
        stored.append(value)
        lock.unlock()
    }

    var values: [Double] {
        lock.lock()
        let copy = stored
        lock.unlock()
        return copy
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsAgree() throws {
        let expected = try RiceMathMaterialsOptical.photonEnergyEv(0.8)
        let bag = Bag()
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            DispatchQueue.global().async {
                if let value = try? RiceMathMaterialsOptical.photonEnergyEv(0.8) {
                    bag.add(value)
                }
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(bag.values.count, 4)
        for value in bag.values {
            XCTAssertEqual(value, expected, accuracy: 0)
        }
    }
}
