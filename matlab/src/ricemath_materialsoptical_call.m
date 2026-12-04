function out = ricemath_materialsoptical_call(name, varargin)
    % RICEMATH_MATERIALSOPTICAL_CALL Call one function of the MEX gateway by name.
    %
    %   out = ricemath_materialsoptical_call(name, args...)
    %
    % Inputs:
    %   name    - character vector, a Rust function name (see the wrappers in
    %             +ricemath/+materialsoptical)
    %   args    - real double or single arrays, broadcast; a single input gives a single result
    %
    % Outputs:
    %   out     - the result of the gateway; its shape follows the inputs
    %
    % Errors:
    %   ricemath:materialsoptical:<kind name> with the error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_materialsoptical_mex(name, varargin{:});
end
