function [out, err] = ellipsometric_angles(varargin)
% ELLIPSOMETRIC_ANGLES Thin-film C library binding.
% Usage: out = ricemath.thinfilm.ellipsometric_angles(r_p, r_s).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   r_p: complex; polarization 0=S, 1=P; struct fields as in C.
%   r_s: complex; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('ellipsometric_angles', {'complex', 'complex'}, 'real', varargin, nargout, {'r_p', 'r_s'});
end
