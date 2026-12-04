function out = ricemath_materialsoptical_call(name, varargin)
    % RICEMATH_MATERIALSOPTICAL_CALL Call one function of the MEX gateway by name.
    %
    %   out = ricemath_materialsoptical_call(name, args...)
    %   name: a Rust function name; args: real arrays, broadcast; out follows the input shape.
    %   Errors: ricemath:materialsoptical:<kind name> with the error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    if strcmp(name, 'parse_tabulated')
        if numel(varargin) ~= 1 || ~ischar(varargin{1}) || ...
                (~isempty(varargin{1}) && ~isrow(varargin{1}))
            error('ricemath:materialsoptical:invalid_input', 'text must be a character vector');
        end
        varargin{1} = unicode2native(varargin{1}, 'UTF-8');
    end
    out = ricemath_materialsoptical_mex(name, varargin{:});
end
