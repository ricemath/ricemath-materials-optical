function [out, err] = evaluate(formula, coefficients, lambda)
% EVALUATE Evaluate a numbered formula.
%
%   out = ricemath.materialsoptical.evaluate(formula, coefficients, lambda)
%   [out, err] = ricemath.materialsoptical.evaluate(formula, coefficients, lambda)
%
% Inputs:
%   formula - real formula number; unit: see the summary above
%   coefficients - real vector; an empty vector is allowed; unit: see the summary above
%   lambda - real array, scalar or the common size; unit: see the summary above
%
% Outputs:
%   out - real array, in the input shape; a single input gives
%   a single result and calls the _f32 export.
%   err - [] on success; on a C status, out is [] and err holds status,
%   kind_name, message and the set fields of the detail.
%
% Errors:
%   One output throws ricemath:materialsoptical:<kind name>.
%   The message uses the Rust display words. Two outputs do not throw.
%
% Copyright (c) 2026 Kevin J. Rice
if nargout > 1
    [out, err] = ricemath_materialsoptical_call('evaluate', formula, coefficients, lambda);
else
    out = ricemath_materialsoptical_call('evaluate', formula, coefficients, lambda);
end
end
