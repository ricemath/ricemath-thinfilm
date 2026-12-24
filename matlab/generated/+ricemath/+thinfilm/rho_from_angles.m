function [out, err] = rho_from_angles(varargin)
% RHO_FROM_ANGLES Thin-film C library binding.
% Usage: out = ricemath.thinfilm.rho_from_angles(psi, delta).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   psi: 1; polarization 0=S, 1=P; struct fields as in C.
%   delta: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('rho_from_angles', {'1', '1'}, 'complex', varargin, nargout, {'psi', 'delta'});
end
