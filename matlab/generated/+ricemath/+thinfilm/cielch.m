function [out, err] = cielch(varargin)
% CIELCH Thin-film C library binding.
% Usage: out = ricemath.thinfilm.cielch(lab).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   lab: 3; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('cielch', {'3'}, 'real', varargin, nargout, {'lab'});
end
