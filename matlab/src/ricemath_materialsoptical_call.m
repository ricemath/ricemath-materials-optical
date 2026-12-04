function out = ricemath_materialsoptical_call(name, varargin)
    % RICEMATH_MATERIALSOPTICAL_CALL Call one function of the MEX gateway by name.
    %
    %   out = ricemath_materialsoptical_call(name, args...)
    %   name: a Rust function name; args: real arrays, broadcast; out follows the input shape.
    %   Errors: ricemath:materialsoptical:<kind name> with the error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_materialsoptical_mex(name, varargin{:});
end
