function [out, err] = tristimulus(varargin)
% TRISTIMULUS Thin-film C library binding.
% Usage: out = ricemath.thinfilm.tristimulus(spectrum, x_weights, y_weights, z_weights).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   spectrum: vector; polarization 0=S, 1=P; struct fields as in C.
%   x_weights: vector; polarization 0=S, 1=P; struct fields as in C.
%   y_weights: vector; polarization 0=S, 1=P; struct fields as in C.
%   z_weights: vector; polarization 0=S, 1=P; struct fields as in C.
% Slices: real vectors; layers has vector index.re, index.im and thickness.
% Slice lengths must match; other inputs are scalars; buffers return columns.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('tristimulus', {'vector', 'vector', 'vector', 'vector'}, 'slice_real', varargin, nargout, {'spectrum', 'x_weights', 'y_weights', 'z_weights'});
end
