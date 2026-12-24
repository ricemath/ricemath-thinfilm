function [out, err] = xyz_from_cielab(varargin)
% XYZ_FROM_CIELAB Thin-film C library binding.
% Usage: out = ricemath.thinfilm.xyz_from_cielab(lab, white).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   lab: 3; polarization 0=S, 1=P; struct fields as in C.
%   white: 3; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('xyz_from_cielab', {'3', '3'}, 'real', varargin, nargout, {'lab', 'white'});
end
