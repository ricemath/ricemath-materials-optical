function [out, err] = ricemath_materialsoptical_call(name, varargin)
    % RICEMATH_MATERIALSOPTICAL_CALL Call one function of the MEX gateway by name.
    %
    %   out = ricemath_materialsoptical_call(name, args...)
    %   name: a Rust function name; args: real arrays, broadcast; out follows the input shape.
    %   Errors: ricemath:materialsoptical:<kind name> with the error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    if any(strcmp(name, {'parse_tabulated', 'parse_formula', 'find'}))
        if isempty(varargin) || ~ischar(varargin{1}) || ...
                (~isempty(varargin{1}) && ~isrow(varargin{1}))
            error('ricemath:materialsoptical:invalid_input', 'text must be a character vector');
        end
        varargin{1} = unicode2native(varargin{1}, 'UTF-8');
    end
    if strcmp(name, 'refractive_index') && isstruct(varargin{1})
        varargin{1}.name = unicode2native(varargin{1}.name, 'UTF-8');
        varargin{1}.references = unicode2native(varargin{1}.references, 'UTF-8');
    end
    [out, err] = ricemath_materialsoptical_mex(name, varargin{:});
    if isempty(err)
        return
    end
    if strcmp(err.kind_name, 'invalid_input') && ~isempty(err.field)
        message = ['invalid input ' err.field ': ' err.reason];
    elseif strcmp(err.kind_name, 'no_value')
        message = ['no value: ' err.reason];
    else
        message = err.reason;
    end
    fields = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for i = 1:numel(fields)
        if ~bitand(uint32(err.set), bitshift(uint32(1), i - 1))
            err = rmfield(err, fields{i});
        end
    end
    err = rmfield(err, 'set');
    err.message = message;
    if nargout < 2
        error(['ricemath:materialsoptical:' err.kind_name], '%s', message);
    end
end
