function [out, err] = fresnel_transmission(varargin)
% FRESNEL_TRANSMISSION Thin-film C library binding.
% Usage: out = ricemath.thinfilm.fresnel_transmission(polarization, incident, transmitted, tangential_index).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   polarization: 1; polarization 0=S, 1=P; struct fields as in C.
%   incident: complex; polarization 0=S, 1=P; struct fields as in C.
%   transmitted: complex; polarization 0=S, 1=P; struct fields as in C.
%   tangential_index: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('fresnel_transmission', {'1', 'complex', 'complex', '1'}, 'complex', varargin, nargout, {'polarization', 'incident', 'transmitted', 'tangential_index'});
end
