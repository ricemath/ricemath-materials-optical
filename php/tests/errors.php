<?php

declare(strict_types=1);

// Errors: a failed C call gives an OpticalException with the kind and the fields of the C detail.

require __DIR__ . '/bootstrap.php';

use RiceMath\MaterialsOptical\ErrorKind;
use RiceMath\MaterialsOptical\MaterialsOptical;
use RiceMath\MaterialsOptical\Measured;
use RiceMath\MaterialsOptical\OpticalException;

try {
    MaterialsOptical::photonEnergyEv(-1.0);
    fail('a negative wavelength must throw');
} catch (OpticalException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind of a bad wavelength');
    check($error->field === 'lambda_um', 'field is lambda_um, got ' . $error->field);
    check($error->reason === 'must be finite and greater than 0', 'reason: ' . $error->reason);
    check($error->detailCode !== 0, 'the detail code is set');
    check(str_contains($error->getMessage(), 'lambda_um'), 'the message names the field');
}

try {
    MaterialsOptical::photonEnergyEvMeasured(new Measured(0.8, -1.0));
    fail('a negative standard deviation must throw');
} catch (OpticalException $error) {
    check($error->field === 'std_dev', 'field is std_dev, got ' . $error->field);
}

try {
    MaterialsOptical::cauchy(0.8, 1.5, [[1.0, 2.0, 3.0]]);
    fail('a row of the wrong width must throw');
} catch (OpticalException $error) {
    check($error->kind === ErrorKind::InvalidInput, 'kind of a bad row');
}

try {
    MaterialsOptical::herzbergerF32(0.8, [1.0, 2.0]);
    fail('a fixed array of the wrong length must throw');
} catch (OpticalException $error) {
    check($error->field === 'values', 'field of a bad fixed array: ' . $error->field);
}

try {
    MaterialsOptical::photonEnergyEvPropagate([0.8], [0.0001, 0.0001]);
    fail('lists of different length must throw');
} catch (OpticalException $error) {
    check($error->field === 'std_dev', 'field of a bad length: ' . $error->field);
}

check(ErrorKind::fromCode(257) === ErrorKind::InvalidInput, 'kind of code 257');
check(ErrorKind::fromCode(2) === ErrorKind::NoValue, 'kind of code 2');
check(ErrorKind::fromCode(99) === ErrorKind::UnknownError, 'kind of an unknown code');
check(MaterialsOptical::errorKind(513) === 1, 'the C library gives kind 1 for code 513');
check(MaterialsOptical::errorKindName(1) === 'invalid_input', 'name of kind 1');
check(MaterialsOptical::noteText(257) !== MaterialsOptical::noteText(99), 'note text of near_limit');

// A result with a note: a standard deviation that is not usable carries a note that is not 0.
$result = MaterialsOptical::drudeMeasured(
    new Measured(1.0, 0.0001),
    new Measured(1.0, 0.0001),
    new Measured(2.0, 0.0001),
    new Measured(1.0, 0.0001),
);
check($result->re->note !== 0 && !$result->re->isClean(), 'drude near a limit has a note');
check(str_starts_with($result->re->noteText(), 'near_limit'), 'note text: ' . $result->re->noteText());
echo "errors: ok\n";
