function out = evaluate(formula, coefficients, lambda)
% EVALUATE Evaluate a numbered formula.
%
%   out = ricemath.materialsoptical.evaluate(formula, coefficients, lambda)
%
% Inputs:
%   formula - real formula number; unit: see the summary above
%   coefficients - real vector; an empty vector is allowed; unit: see the summary above
%   lambda - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%
% Errors:
%   ricemath:materialsoptical:<kind name> with the error detail text.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_materialsoptical_call('evaluate', formula, coefficients, lambda);
end
