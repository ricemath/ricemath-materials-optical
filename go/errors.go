package materialsoptical

import "errors"

// ErrInvalidInput identifies invalid function arguments.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which the model has no finite value.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes an invalid argument, in signature order.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why a model has no finite value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
