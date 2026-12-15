package Math::RiceMath::MaterialsOptical;
use strict;
use warnings;
use Carp qw(croak);
use Exporter 'import';
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus::Buffer                 qw(scalar_to_buffer buffer_to_scalar);
use Math::RiceMath::MaterialsOptical::FFI qw(ffi record_type throw_detail);
our $VERSION = 'v0.1.1';

sub library_names {
    my ($os) = @_;
    return qw(ricemath_materials_optical_capi.dll libricemath_materials_optical_capi.dll)
        if $os eq 'MSWin32';
    return 'libricemath_materials_optical_capi.dylib' if $os eq 'darwin';
    return 'libricemath_materials_optical_capi.so';
}

sub library_in_dirs {
    my ( $names, @dirs ) = @_;
    for my $dir (@dirs) {
        next if !defined $dir || ref $dir || !length $dir;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub _alien_libraries {
    my @paths = eval {
        require Alien::RiceMath;
        Alien::RiceMath->dynamic_libs;
    };
    return @paths;
}

sub _check_libraries {
    my @paths = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_materials_optical_capi' );
    };
    return @paths;
}

sub library_system_dirs {
    my ($os) = @_;
    my $variable
        = $os eq 'MSWin32' ? 'PATH'
        : $os eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
        :                    'LD_LIBRARY_PATH';
    my $separator = $os eq 'MSWin32' ? qr/;/smx : qr/:/smx;
    return (
        split( $separator, $ENV{$variable} // q{} ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib)
    );
}

sub library_path {
    my @names = library_names($^O);

    # Preserve the original binding's environment variable for existing callers.
    for my $variable (qw(RICEMATH_MATOPTICAL_LIB RICEMATH_MATERIALS_OPTICAL_LIB)) {
        my $path = $ENV{$variable};
        next         if !defined $path || !length $path;
        return $path if -f $path;
        return _library_not_found( "${variable}=$path", @names );
    }
    for my $path ( _alien_libraries() ) {
        return $path if defined $path && -f $path;
    }
    my @share = map {
        File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-MaterialsOptical' )
    } grep { !ref $_ } @INC;
    my $path = library_in_dirs( \@names, @share );
    return $path if defined $path;
    for my $found ( _check_libraries() ) {
        return $found if defined $found && -f $found;
    }
    $path = library_in_dirs( \@names, library_system_dirs($^O) );
    return $path if defined $path;
    my $root = File::Spec->catdir( dirname(__FILE__), ( File::Spec->updir ) x 4 );
    $path = library_in_dirs( \@names, File::Spec->catdir( $root, 'target', 'release' ) );
    return $path if defined $path;
    return _library_not_found( 'RICEMATH_MATOPTICAL_LIB is unset', @names );
}

sub _library_not_found {
    my ( $detail, @names ) = @_;
    return Math::RiceMath::MaterialsOptical::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    =>
            "library not found: $detail; tried @names in Alien, share, system and target/release. "
            . 'Set RICEMATH_MATOPTICAL_LIB. Get a native archive from '
            . 'https://github.com/ricemath/ricemath-materials-optical/releases',
    );
}

# name, arguments (*N rows, =N fixed), output; C names add rm_materialsoptical_ and _f32.
my @TABLE = (
    [ 'brendel_bormann',               'omega omega_p f0 gamma0 oscillators*4', 'complex' ],
    [ 'cauchy',                        'lambda a terms*2',                      'real' ],
    [ 'conrady',                       'lambda a b c',                          'real' ],
    [ 'herzberger',                    'lambda c=6',                            'real' ],
    [ 'cauchy_derivatives',            'lambda a terms*2',                      'd3' ],
    [ 'conrady_derivatives',           'lambda a b c',                          'd3' ],
    [ 'herzberger_derivatives',        'lambda c=6',                            'd3' ],
    [ 'group_index',                   'lambda n dn_dlambda',                   'real' ],
    [ 'group_velocity_dispersion',     'lambda d2n_dlambda2',                   'real' ],
    [ 'dispersion_parameter',          'lambda d2n_dlambda2',                   'real' ],
    [ 'abbe_number',                   'n_d n_f n_c',                           'real' ],
    [ 'gas',                           'lambda a terms*2',                      'real' ],
    [ 'retro',                         'lambda c=4',                            'real' ],
    [ 'exotic',                        'lambda c=6',                            'real' ],
    [ 'gas_derivatives',               'lambda a terms*2',                      'd3' ],
    [ 'retro_derivatives',             'lambda c=4',                            'd3' ],
    [ 'exotic_derivatives',            'lambda c=6',                            'd3' ],
    [ 'parse_formula',                 'text',                                  'formula' ],
    [ 'parse_tabulated',               'text out',                              'rows' ],
    [ 'nk_from_permittivity',          'eps',                                   'complex' ],
    [ 'permittivity_from_nk',          'n k',                                   'complex' ],
    [ 'absorption_coefficient',        'k lambda',                              'real' ],
    [ 'photon_energy_ev',              'lambda_um',                             'real' ],
    [ 'wavelength_um',                 'energy_ev',                             'real' ],
    [ 'extinction_coefficient',        'alpha lambda',                          'real' ],
    [ 'wavenumber_per_cm',             'lambda_um',                             'real' ],
    [ 'wavelength_from_wavenumber_um', 'wavenumber_per_cm',                     'real' ],
    [ 'frequency_thz',                 'lambda_um',                             'real' ],
    [ 'wavelength_from_frequency_um',  'frequency_thz',                         'real' ],
    [ 'drude',                         'omega eps_inf omega_p gamma',           'complex' ],
    [ 'tauc_lorentz',                  'energy eps_inf a e0 c eg',              'complex' ],
    [ 'lorentz',                       'omega eps_inf oscillators*3',           'complex' ],
    [ 'drude_lorentz',                 'omega omega_p f0 gamma0 oscillators*3', 'complex' ],
    [ 'polynomial',                    'lambda a terms*2',                      'real' ],
    [ 'polynomial_derivatives',        'lambda a terms*2',                      'd3' ],
    [ 'sellmeier',                     'lambda a terms*2',                      'real' ],
    [ 'sellmeier2',                    'lambda a terms*2',                      'real' ],
    [ 'sellmeier_derivatives',         'lambda a terms*2',                      'd3' ],
    [ 'formula4',                      'lambda c=17',                           'real' ],
    [ 'formula4_derivatives',          'lambda c=17',                           'd3' ],
    [ 'evaluate',                      'formula coefficients*1 lambda',         'real' ],
    [ 'material',                      'index',                                 'material' ],
    [ 'find',                          'text',                                  'material' ],
    [ 'refractive_index',              'material lambda_um',                    'real' ],
    [ 'interpolate_nk',                'lambda table*3',                        'complex' ],
    [ 'kk_eps1',                       'energy eps_inf table*2',                'real' ],
);
our @EXPORT_OK = map { ( $_->[0], $_->[0] . '_f32' ) } @TABLE;

sub _buffer {
    my ( $ctx, $bytes ) = @_;
    push @{ $ctx->{bufs} }, $bytes;
    my ($ptr) = scalar_to_buffer( $ctx->{bufs}[-1] );
    return $ptr;
}

sub _marshal {
    my ( $ctx, $f32, $arg, $value ) = @_;
    return _record_arg( $ctx, $f32, $arg, $value ) if $arg eq 'eps' || $arg eq 'material';
    return $value if $arg !~ m{[*=]|\A(?:text|out)\z}smx;
    my ( $kind, $width ) = $arg =~ m{([*=])(\d+)}smx;
    if ( $arg eq 'text' ) {
        my $text = "$value";
        utf8::encode($text) if utf8::is_utf8($text);
        return ( _buffer( $ctx, $text . "\0" ), length $text );
    }
    if ( $arg eq 'out' ) {
        my $ptr = _buffer( $ctx, "\0" x ( $value * 3 * ( $f32 ? 4 : 8 ) + 1 ) );
        $ctx->{rows_at} = $#{ $ctx->{bufs} };
        return ( $ptr, $value );
    }
    my @flat = @{$value};
    croak "$arg: need rows of $width values"
        if @flat % $width || ( $kind eq '=' && @flat != $width );
    my @ptr = ( _buffer( $ctx, pack( ( $f32 ? 'f*' : 'd*' ), @flat ) . "\0" ) );
    return $kind eq '=' ? @ptr : ( @ptr, scalar(@flat) / $width );
}

sub _record_arg {
    my ( $ctx, $f32, $arg, $value ) = @_;
    my $class = 'Math::RiceMath::MaterialsOptical::FFI::'
        . ( $arg eq 'eps' ? 'Complex' . ( $f32 ? '_f32' : q{} ) : 'Material' );
    my $entry = $class->new;
    push @{ $ctx->{records} }, $entry;
    if ( $arg eq 'eps' ) {
        $entry->$_( $value->{$_} ) for qw(re im);
        return $entry;
    }
    for my $field (qw(name references)) {
        my $text = $value->{$field};
        utf8::encode($text) if utf8::is_utf8($text);
        $entry->$field( _buffer( $ctx, $text . "\0" ) );
        my $len = $field . '_len';
        $entry->$len( length $text );
    }
    $entry->formula( $value->{formula} );
    $entry->range_um( $value->{range_um} );
    $entry->coefficients( _buffer( $ctx, pack 'd*', @{ $value->{coefficients} } ) );
    $entry->coefficients_len( scalar @{ $value->{coefficients} } );
    return $entry;
}

sub _material_result {
    my ($out) = @_;
    return if !$out->present;
    my %texts;
    for my $field (qw(name references)) {
        my $len = $field . '_len';
        $texts{$field} = buffer_to_scalar( $out->$field, $out->$len );
    }
    return {
        formula      => $out->formula,
        range_um     => $out->range_um,
        coefficients =>
            [ unpack 'd*', buffer_to_scalar( $out->coefficients, 8 * $out->coefficients_len ) ],
        %texts
    };
}

sub _arg_type {
    my ( $arg, $f32 ) = @_;
    return ( 'opaque', 'size_t' )  if $arg =~ m{[*]|\A(?:text|out)\z}smx;
    return 'opaque'                if $arg =~ /=/smx;
    return 'size_t'                if $arg eq 'index';
    return 'uint8'                 if $arg eq 'formula';
    return record_type('Material') if $arg eq 'material';
    return 'record(Math::RiceMath::MaterialsOptical::FFI::Complex' . ( $f32 ? '_f32' : q{} ) . ')'
        if $arg eq 'eps';
    return $f32 ? 'float' : 'double';
}

sub _out_args {
    my ( $ctx, $f32, $kind ) = @_;
    if ( $kind eq 'complex' || $kind eq 'formula' || $kind eq 'material' ) {
        my $class
            = 'Math::RiceMath::MaterialsOptical::FFI::'
            . ucfirst($kind)
            . ( $f32 && $kind ne 'material' ? '_f32' : q{} );
        $ctx->{out} = $class->new;
        return $ctx->{out};
    }
    my $ptr = _buffer( $ctx, "\0" x 25 );
    $ctx->{out} = \$ctx->{bufs}[-1];
    return $ptr;
}

sub _result {
    my ( $ctx, $f32, $kind ) = @_;
    my $fmt = $f32 ? 'f' : 'd';
    my $out = $ctx->{out};
    return _material_result($out)             if $kind eq 'material';
    return { re => $out->re, im => $out->im } if $kind eq 'complex';
    if ( $kind eq 'formula' ) {
        return {
            ( map { $_ => $out->$_ } qw(formula range_um coefficients count) ),
            references => $out->references_len
            ? buffer_to_scalar( $out->references, $out->references_len )
            : q{}
        };
    }
    return [ unpack "${fmt}3", ${$out} ] if $kind eq 'd3';
    return unpack( $fmt, ${$out} )       if $kind eq 'real';
    my ($written) = unpack 'Q', ${$out};
    my @flat = unpack "${fmt}*", $ctx->{bufs}[ $ctx->{rows_at} ];
    return [ map { [ @flat[ 3 * $_ .. 3 * $_ + 2 ] ] } 0 .. $written - 1 ];
}

sub _make_sub {
    my ( $name, $list, $out, $f32 ) = @_;
    my @args  = split q{ }, $list;
    my $cname = 'rm_materialsoptical_' . $name . ( $f32 ? '_f32' : q{} );
    my @types = map { _arg_type( $_, $f32 ) } @args;
    my $result
        = $out =~ /\A(?:complex|formula|material)\z/smx
        ? record_type( ucfirst($out) . ( $f32 && $out ne 'material' ? '_f32' : q{} ) )
        : 'opaque';
    my $call;
    return sub {
        my @in = @_;
        croak "$name: expected " . scalar(@args) . ' arguments' if @in != @args;
        $call
            ||= ffi()->function( $cname => [ @types, $result, record_type('Detail') ] => 'sint32' );
        my $ctx = { bufs => [] };
        my @c   = map { _marshal( $ctx, $f32, $args[$_], $in[$_] ) } 0 .. $#args;
        push @c, _out_args( $ctx, $f32, $out );
        my $detail = Math::RiceMath::MaterialsOptical::FFI::Detail->new;
        my $code   = $call->call( @c, $detail );
        throw_detail( $code, $detail ) if $code;
        return _result( $ctx, $f32, $out );
    };
}
for my $row (@TABLE) {
    for my $f32 ( 0, 1 ) {
        my $full = __PACKAGE__ . q{::} . $row->[0] . ( $f32 ? '_f32' : q{} );
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- subs are made from the one table
        no strict 'refs';
        *{$full} = _make_sub( @{$row}, $f32 );
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::MaterialsOptical - refractive index, absorption and dispersion of optical materials

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::MaterialsOptical qw(cauchy photon_energy_ev group_index);

    printf "cauchy n = %.6f\n", cauchy( 2, 1.5, [ 0.04, -2 ] );
    printf "photon energy = %.6f eV\n", photon_energy_ev(0.5);
    printf "group index = %.6f\n", group_index( 2, 1.5, -0.01 );

This prints C<cauchy n = 1.510000>, C<photon energy = 2.479684 eV>, and C<group index = 1.520000> on separate lines. The coefficients are test numbers, not a material fit.

=head1 DESCRIPTION

This library calculates how light bends, slows down and fades in materials. It provides refractive index models, permittivity models, dispersion, unit conversions, table interpolation and data readers. It includes 13 material records. It calls the verified Rust core through the C shared library C<ricemath-materials-optical-capi> with L<FFI::Platypus>. Get prebuilt binaries from L<https://github.com/ricemath/ricemath-materials-optical/releases>. Set C<RICEMATH_MATOPTICAL_LIB> to the full library path.

=head1 INSTALLATION

Install the prebuilt C<ricemath-materials-optical-capi> shared library from L<https://github.com/ricemath/ricemath-materials-optical/releases>. Put it in a system library folder, or set C<RICEMATH_MATOPTICAL_LIB> to its full path. Then install the Perl distribution:

    cpanm Math::RiceMath::MaterialsOptical

Use Perl 5.20 or later and C<FFI::Platypus> 2.00 or later. Tests also need C<Test2::V0>. The Perl distribution has no native code of its own. The module loads the C library at the first function call. The older C<RICEMATH_MATERIALS_OPTICAL_LIB> variable is also accepted. C<RICEMATH_MATOPTICAL_LIB> takes precedence. A missing explicit path throws C<LibraryNotFound> without further search. Otherwise the loader checks optional Alien::RiceMath dynamic libraries, C<auto/share/dist/Math-RiceMath-MaterialsOptical> directories under C<@INC>, optional FFI::CheckLib, platform paths, standard library directories, and the checkout's C<target/release> directory, in that order. Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>. The optional discovery modules are not required dependencies.

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK> with an explicit import:

    use Math::RiceMath::MaterialsOptical qw(sellmeier sellmeier_f32);

Each function below and its C<_f32> form is in C<@EXPORT_OK>. You can also use the full package name without an import.

=head1 FUNCTIONS

Arguments are positional.
Slices are flat array references: C<[b1, c1, b2, c2]> holds two pairs.
Fixed arrays must have the stated number of values.
Complex inputs and outputs are hash references with C<re> and C<im>.
A derivative result is C<[n, dn/dlambda, d2n/dlambda2]>.
Wavelengths use the unit of the coefficients, normally micrometres (um).
Group velocity dispersion uses ps^2/km and dispersion uses ps/(nm km),
for wavelengths in um and second derivatives in 1/um^2.
All calculation functions can throw C<LibraryNotFound> or an FFI loading error.
Wrong argument counts and bad array shapes throw ordinary Perl errors.
The C<InvalidInput> and C<NoValue> names below mean subclasses of
C<Math::RiceMath::MaterialsOptical::Error>; see L</ERRORS>.
Examples assume an explicit import of each function used.

=head2 brendel_bormann

C<brendel_bormann>: Tells you how a metal answers light of one frequency, when its absorption bands are wide and smooth. Use it when narrow Lorentz bands fit badly.
Call: C<brendel_bormann( $omega, $omega_p, $f0, $gamma0, $oscillators )>. C<omega> (Number, one frequency unit): the frequency. Finite and greater than 0. C<omega_p> (Number, same frequency unit): the plasma frequency. Finite, not negative. C<f0> (Number, none): the strength of the free-electron term. Finite, not negative. C<gamma0> (Number, same frequency unit): the damping of that term. Finite, not negative. C<oscillators> (Array reference (flat), formula units): rows of C<[strength, resonance frequency, damping, width]>. The strength is finite. The resonance and the damping are not negative. The width is above 0.
Returns: Hash reference C<{ re, im }>. The complex relative permittivity. C<re> is the real part. C<im> is the imaginary part. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. An input breaks its rule; or a part of the result is not finite.

    my $eps = brendel_bormann( 2, 9, 0.5, 0.1, [ 0.5, 3, 0.1, 0.2 ] );

=head2 brendel_bormann_f32

C<brendel_bormann_f32> is the single precision form of L</brendel_bormann>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $eps = brendel_bormann_f32( 2, 9, 0.5, 0.1, [ 0.5, 3, 0.1, 0.2 ] );>.

=head2 cauchy

C<cauchy>: Tells you the refractive index from a Cauchy power series. Use it for formula 5 of the database.
Call: C<cauchy( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): the constant term. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[coefficient, power]> pairs. Both are finite.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

    my $n = cauchy( 2, 1.5, [ 0.04, -2 ] );

=head2 cauchy_f32

C<cauchy_f32> is the single precision form of L</cauchy>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = cauchy_f32( 2, 1.5, [ 0.04, -2 ] );>.

=head2 conrady

C<conrady>: Tells you the refractive index from the three Conrady numbers of a glass.
Call: C<conrady( $lambda, $a, $b, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): the three Conrady numbers. Each is finite. C<b> (Number, none): the three Conrady numbers. Each is finite. C<c> (Number, none): the three Conrady numbers. Each is finite.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

    my $n = conrady( 2, 1.5, 0.04, 0.001 );

=head2 conrady_f32

C<conrady_f32> is the single precision form of L</conrady>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = conrady_f32( 2, 1.5, 0.04, 0.001 );>.

=head2 herzberger

C<herzberger>: Tells you the refractive index from the six Herzberger numbers. Use it for formula 7 of the database.
Call: C<herzberger( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 6 coefficients. Each is finite.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

    my $n = herzberger( 2, [ 1.5, 0.01, 0.001, 0.0001, 0, 0 ] );

=head2 herzberger_f32

C<herzberger_f32> is the single precision form of L</herzberger>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = herzberger_f32( 2, [ 1.5, 0.01, 0.001, 0.0001, 0, 0 ] );>.

=head2 cauchy_derivatives

C<cauchy_derivatives>: Calculates the cauchy index and its first two wavelength derivatives.
Call: C<cauchy_derivatives( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): the constant term. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[coefficient, power]> pairs. Both are finite.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; or the index is not finite or not above 0.

    my $n = cauchy_derivatives( 2, 1.5, [ 0.04, -2 ] );

=head2 cauchy_derivatives_f32

C<cauchy_derivatives_f32> is the single precision form of L</cauchy_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = cauchy_derivatives_f32( 2, 1.5, [ 0.04, -2 ] );>.

=head2 conrady_derivatives

C<conrady_derivatives>: Calculates the conrady index and its first two wavelength derivatives.
Call: C<conrady_derivatives( $lambda, $a, $b, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): the three Conrady numbers. Each is finite. C<b> (Number, none): the three Conrady numbers. Each is finite. C<c> (Number, none): the three Conrady numbers. Each is finite.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a number is not finite; or the index is not finite or not above 0.

    my $n = conrady_derivatives( 2, 1.5, 0.04, 0.001 );

=head2 conrady_derivatives_f32

C<conrady_derivatives_f32> is the single precision form of L</conrady_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = conrady_derivatives_f32( 2, 1.5, 0.04, 0.001 );>.

=head2 herzberger_derivatives

C<herzberger_derivatives>: Calculates the herzberger index and its first two wavelength derivatives.
Call: C<herzberger_derivatives( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 6 coefficients. Each is finite.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; the denominator is 0; or the index is not finite or not above 0.

    my $n = herzberger_derivatives( 2, [ 1.5, 0.01, 0.001, 0.0001, 0, 0 ] );

=head2 herzberger_derivatives_f32

C<herzberger_derivatives_f32> is the single precision form of L</herzberger_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = herzberger_derivatives_f32( 2, [ 1.5, 0.01, 0.001, 0.0001, 0, 0 ] );>.

=head2 group_index

C<group_index>: Tells you how fast a pulse of light travels in a material, as an index. Use it for short pulses and fibre timing.
Call: C<group_index( $lambda, $n, $dn_dlambda )>. C<lambda> (Number, any length unit): the wavelength. Finite and greater than 0. C<n> (Number, none): the refractive index. Finite and greater than 0. C<dn_dlambda> (Number, 1 / wavelength unit): the rate of change of C<n> with the wavelength. Finite. It uses the inverse of the wavelength unit.
Returns: Number. The group index, no unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite.

    my $ng = group_index( 2, 1.5, -0.01 );

=head2 group_index_f32

C<group_index_f32> is the single precision form of L</group_index>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $ng = group_index_f32( 2, 1.5, -0.01 );>.

=head2 group_velocity_dispersion

C<group_velocity_dispersion>: Tells you how much a pulse of light spreads out as it travels in a material. Use it for fibre and waveguide design.
Call: C<group_velocity_dispersion( $lambda, $d2n_dlambda2 )>. C<lambda> (Number, any length unit): the wavelength. Finite and greater than 0. C<d2n_dlambda2> (Number, 1 / wavelength unit squared): the second rate of change of C<n> with the wavelength. Finite.
Returns: Number. The group velocity dispersion. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite.

    my $g = group_velocity_dispersion( 2, 0.01 );

=head2 group_velocity_dispersion_f32

C<group_velocity_dispersion_f32> is the single precision form of L</group_velocity_dispersion>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $g = group_velocity_dispersion_f32( 2, 0.01 );>.

=head2 dispersion_parameter

C<dispersion_parameter>: Tells you how much pulses spread in a fibre, in the form that telecom engineers use (the D number).
Call: C<dispersion_parameter( $lambda, $d2n_dlambda2 )>. C<lambda> (Number, any length unit): the wavelength. Finite and greater than 0. C<d2n_dlambda2> (Number, 1 / wavelength unit squared): the second rate of change of C<n> with the wavelength. Finite.
Returns: Number. The dispersion parameter. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite.

    my $d = dispersion_parameter( 2, 0.01 );

=head2 dispersion_parameter_f32

C<dispersion_parameter_f32> is the single precision form of L</dispersion_parameter>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $d = dispersion_parameter_f32( 2, 0.01 );>.

=head2 abbe_number

C<abbe_number>: Tells you how strongly a glass spreads colours. A high number means little spread. Use it to sort glasses.
Call: C<abbe_number( $n_d, $n_f, $n_c )>. C<n_d> (Number, none): the index at the yellow d line. Finite and greater than 0. C<n_f> (Number, none): the index at the blue F line. Finite and greater than 0. C<n_c> (Number, none): the index at the red C line. Finite and greater than 0.
Returns: Number. The Abbe number, no unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. An input breaks its rule; C<n_f> equals C<n_c>; or the result is not finite.

    my $v = abbe_number( 1.5168, 1.5224, 1.5143 );

=head2 abbe_number_f32

C<abbe_number_f32> is the single precision form of L</abbe_number>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $v = abbe_number_f32( 1.5168, 1.5224, 1.5143 );>.

=head2 gas

C<gas>: Tells you the refractive index of a gas at one wavelength. Use it for formula 6 of the database.
Call: C<gas( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): a constant offset. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[strength, resonance]> pairs. Both are finite.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

    my $n = gas( 2, 1, [ 0.0005, 0.1 ] );

=head2 gas_f32

C<gas_f32> is the single precision form of L</gas>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = gas_f32( 2, 1, [ 0.0005, 0.1 ] );>.

=head2 retro

C<retro>: Tells you the refractive index for formula 8 of the database. Use it when a material lists four numbers for that formula.
Call: C<retro( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 4 coefficients. Each is finite.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

    my $n = retro( 2, [ 0.5, 0.01, 0.1, 0 ] );

=head2 retro_f32

C<retro_f32> is the single precision form of L</retro>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = retro_f32( 2, [ 0.5, 0.01, 0.1, 0 ] );>.

=head2 exotic

C<exotic>: Tells you the refractive index for formula 9 of the database. Use it when a material lists six numbers for that formula.
Call: C<exotic( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 6 coefficients. Each is finite.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

    my $n = exotic( 2, [ 1.5, 0.01, 0.1, 0, 0, 0 ] );

=head2 exotic_f32

C<exotic_f32> is the single precision form of L</exotic>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = exotic_f32( 2, [ 1.5, 0.01, 0.1, 0, 0, 0 ] );>.

=head2 gas_derivatives

C<gas_derivatives>: Calculates the gas index and its first two wavelength derivatives.
Call: C<gas_derivatives( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): a constant offset. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[strength, resonance]> pairs. Both are finite.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the index is not finite or not above 0.

    my $n = gas_derivatives( 2, 1, [ 0.0005, 0.1 ] );

=head2 gas_derivatives_f32

C<gas_derivatives_f32> is the single precision form of L</gas_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = gas_derivatives_f32( 2, 1, [ 0.0005, 0.1 ] );>.

=head2 retro_derivatives

C<retro_derivatives>: Calculates the retro index and its first two wavelength derivatives.
Call: C<retro_derivatives( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 4 coefficients. Each is finite.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; the right-hand side is 1 or more; or the result is not finite or not above 0.

    my $n = retro_derivatives( 2, [ 0.5, 0.01, 0.1, 0 ] );

=head2 retro_derivatives_f32

C<retro_derivatives_f32> is the single precision form of L</retro_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = retro_derivatives_f32( 2, [ 0.5, 0.01, 0.1, 0 ] );>.

=head2 exotic_derivatives

C<exotic_derivatives>: Calculates the exotic index and its first two wavelength derivatives.
Call: C<exotic_derivatives( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 6 coefficients. Each is finite.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a denominator is 0; or the result is not finite or not above 0.

    my $n = exotic_derivatives( 2, [ 1.5, 0.01, 0.1, 0, 0, 0 ] );

=head2 exotic_derivatives_f32

C<exotic_derivatives_f32> is the single precision form of L</exotic_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = exotic_derivatives_f32( 2, [ 1.5, 0.01, 0.1, 0, 0, 0 ] );>.

=head2 parse_formula

C<parse_formula>: Reads the text of a refractiveindex.info data file and gives you its formula number, wavelength range and numbers. Use it to load a material that is not built in.
Call: C<parse_formula( $text )>. C<text> (String, UTF-8 text): the file text. It must hold a formula entry with a type from 1 to 9, a wavelength range that rises, and 1 to 17 numbers.
Returns: Formula hash reference. An entry with the formula number, the range, 17 coefficients, the count and the reference. The hash has the fields C<formula> (number 1 to 9), C<range_um> (array reference with 2 wavelengths in um), C<coefficients> (array reference with 17 numbers, padded with zeros), C<count> (how many numbers the text gave) and C<references> (text). Errors: InvalidInput for a domain or text format error.

    my $text = "DATA:\n  - type: formula 1\n    wavelength_range: 0.2 2.0\n    coefficients: 0 1.25 1\n"; my $f    = parse_formula($text);

=head2 parse_formula_f32

C<parse_formula_f32> is the single precision form of L</parse_formula>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $text = "DATA:\n  - type: formula 1\n    wavelength_range: 0.2 2.0\n    coefficients: 0 1.25 1\n"; my $f    = parse_formula_f32($text);>.

=head2 parse_tabulated

C<parse_tabulated>: Reads the text of a data file that holds a table of wavelength, C<n> and C<k>. Use it to load measured data for C<interpolate_nk>.
Call: C<parse_tabulated( $text, $out )>. C<text> (String, UTF-8 text): the file text with rows of three numbers. Wavelengths must be finite, positive and strictly increasing. Each n and k must be finite and not negative. C<out> (Integer, rows): a space for the rows that you give. Use a nonnegative integer capacity large enough for all rows.
Returns: Array reference of C<[wavelength, n, k]> rows. Each row is an array reference with the wavelength in um, C<n> and C<k>. The call gives no partial result when it throws. Errors: InvalidInput for a domain or text format error.

    my $text = "DATA:\n  - type: tabulated nk\n    data: |\n      1.0 1.5 0.01\n      2.0 1.6 0.02\n"; my $rows = parse_tabulated( $text, 4 );

=head2 parse_tabulated_f32

C<parse_tabulated_f32> is the single precision form of L</parse_tabulated>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $text = "DATA:\n  - type: tabulated nk\n    data: |\n      1.0 1.5 0.01\n      2.0 1.6 0.02\n"; my $rows = parse_tabulated_f32( $text, 4 );>.

=head2 nk_from_permittivity

C<nk_from_permittivity>: Turns a relative permittivity into the refractive index C<n> and the absorption number C<k>. Use it after a model of light and electrons.
Call: C<nk_from_permittivity( $eps )>. C<eps> (Hash reference { re, im }, none): the complex relative permittivity. The real part is finite. The imaginary part is finite and not negative.
Returns: Hash reference C<{ re, im }>. A complex number: C<n> (real part) and C<k> (imaginary part). C<re> is the real part. C<im> is the imaginary part. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A part of the input breaks its rule; or a part of the result is not finite.

    my $nk = nk_from_permittivity( { re => 2.24, im => 0.3 } );

=head2 nk_from_permittivity_f32

C<nk_from_permittivity_f32> is the single precision form of L</nk_from_permittivity>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $nk = nk_from_permittivity_f32( { re =E<gt> 2.24, im =E<gt> 0.3 } );>.

=head2 permittivity_from_nk

C<permittivity_from_nk>: Turns a refractive index C<n> and an absorption number C<k> into a relative permittivity. Use it to go from measured data to a model.
Call: C<permittivity_from_nk( $n, $k )>. C<n> (Number, none): the refractive index. Finite, not negative. C<k> (Number, none): the extinction coefficient. Finite, not negative.
Returns: Hash reference C<{ re, im }>. The complex relative permittivity. C<re> is the real part. C<im> is the imaginary part. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. An input breaks its rule; or a part of the result is not finite.

    my $eps = permittivity_from_nk( 1.5, 0.1 );

=head2 permittivity_from_nk_f32

C<permittivity_from_nk_f32> is the single precision form of L</permittivity_from_nk>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $eps = permittivity_from_nk_f32( 1.5, 0.1 );>.

=head2 absorption_coefficient

C<absorption_coefficient>: Tells you how fast light fades inside a material, per unit of length. Use it when you know C<k> and the wavelength.
Call: C<absorption_coefficient( $k, $lambda )>. C<k> (Number, none): the extinction coefficient. Finite, not negative. C<lambda> (Number, any length unit): the wavelength, in any unit of length. Finite and greater than 0.
Returns: Number. The absorption per unit of length of the wavelength unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite.

    my $alpha = absorption_coefficient( 0.1, 0.5 );

=head2 absorption_coefficient_f32

C<absorption_coefficient_f32> is the single precision form of L</absorption_coefficient>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $alpha = absorption_coefficient_f32( 0.1, 0.5 );>.

=head2 photon_energy_ev

C<photon_energy_ev>: Tells you the energy of one light particle (photon) in electron volts (eV), when you know the wavelength.
Call: C<photon_energy_ev( $lambda_um )>. C<lambda_um> (Number, um): the vacuum wavelength, in micrometres (um). Finite and greater than 0.
Returns: Number. The energy in eV. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. The wavelength breaks its rule; or the result is not finite.

    my $e = photon_energy_ev(0.5);

=head2 photon_energy_ev_f32

C<photon_energy_ev_f32> is the single precision form of L</photon_energy_ev>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $e = photon_energy_ev_f32(0.5);>.

=head2 wavelength_um

C<wavelength_um>: Tells you the wavelength of light in micrometres (um), when you know the photon energy.
Call: C<wavelength_um( $energy_ev )>. C<energy_ev> (Number, eV): the photon energy, in eV. Finite and greater than 0.
Returns: Number. The vacuum wavelength in um. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. The energy breaks its rule; or the result is not finite.

    my $l = wavelength_um(2);

=head2 wavelength_um_f32

C<wavelength_um_f32> is the single precision form of L</wavelength_um>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $l = wavelength_um_f32(2);>.

=head2 extinction_coefficient

C<extinction_coefficient>: Converts absorption per unit length to the extinction coefficient k.
Call: C<extinction_coefficient( $alpha, $lambda )>. alpha is finite and not negative. lambda is finite and above 0. Use matching inverse length and length units.
Returns: Number: the dimensionless k. Errors: InvalidInput for a domain error. NoValue if a result is not finite.

    my $k = extinction_coefficient( 1, 0.5 );

=head2 extinction_coefficient_f32

C<extinction_coefficient_f32> is the single precision form of L</extinction_coefficient>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $k = extinction_coefficient_f32( 1, 0.5 );>.

=head2 wavenumber_per_cm

C<wavenumber_per_cm>: Converts wavelength in um to wavenumber in 1/cm.
Call: C<wavenumber_per_cm( $lambda_um )>. lambda_um is finite and above 0.
Returns: Number: the wavenumber in 1/cm. Errors: InvalidInput for a domain error. NoValue if a result is not finite.

    my $w = wavenumber_per_cm(0.5);

=head2 wavenumber_per_cm_f32

C<wavenumber_per_cm_f32> is the single precision form of L</wavenumber_per_cm>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $w = wavenumber_per_cm_f32(0.5);>.

=head2 wavelength_from_wavenumber_um

C<wavelength_from_wavenumber_um>: Converts wavenumber in 1/cm to wavelength in um.
Call: C<wavelength_from_wavenumber_um( $wavenumber_per_cm )>. wavenumber_per_cm is finite and above 0.
Returns: Number: the wavelength in um. Errors: InvalidInput for a domain error. NoValue if a result is not finite.

    my $l = wavelength_from_wavenumber_um(20000);

=head2 wavelength_from_wavenumber_um_f32

C<wavelength_from_wavenumber_um_f32> is the single precision form of L</wavelength_from_wavenumber_um>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $l = wavelength_from_wavenumber_um_f32(20000);>.

=head2 frequency_thz

C<frequency_thz>: Converts wavelength in um to frequency in THz.
Call: C<frequency_thz( $lambda_um )>. lambda_um is finite and above 0.
Returns: Number: the frequency in THz. Errors: InvalidInput for a domain error. NoValue if a result is not finite.

    my $f = frequency_thz(0.5);

=head2 frequency_thz_f32

C<frequency_thz_f32> is the single precision form of L</frequency_thz>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $f = frequency_thz_f32(0.5);>.

=head2 wavelength_from_frequency_um

C<wavelength_from_frequency_um>: Converts frequency in THz to wavelength in um.
Call: C<wavelength_from_frequency_um( $frequency_thz )>. frequency_thz is finite and above 0.
Returns: Number: the wavelength in um. Errors: InvalidInput for a domain error. NoValue if a result is not finite.

    my $l = wavelength_from_frequency_um(600);

=head2 wavelength_from_frequency_um_f32

C<wavelength_from_frequency_um_f32> is the single precision form of L</wavelength_from_frequency_um>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $l = wavelength_from_frequency_um_f32(600);>.

=head2 drude

C<drude>: Tells you how a metal answers light of one frequency, in the Drude model. Use it for metals.
Call: C<drude( $omega, $eps_inf, $omega_p, $gamma )>. C<omega> (Number, one frequency unit): the frequency. Finite and greater than 0. C<eps_inf> (Number, none): the permittivity at very high frequency. Any finite number. C<omega_p> (Number, same frequency unit): the plasma frequency. Finite, not negative. C<gamma> (Number, same frequency unit): the damping. Finite, not negative. All frequencies use the same unit.
Returns: Hash reference C<{ re, im }>. The complex relative permittivity. C<re> is the real part. C<im> is the imaginary part. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. An input breaks its rule; or a result is not finite.

    my $eps = drude( 2, 1, 9, 0.1 );

=head2 drude_f32

C<drude_f32> is the single precision form of L</drude>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $eps = drude_f32( 2, 1, 9, 0.1 );>.

=head2 tauc_lorentz

C<tauc_lorentz>: Calculates relative permittivity for a dielectric with an absorption gap.
Call: C<tauc_lorentz( $energy, $eps_inf, $a, $e0, $c, $eg )>. All inputs are finite. energy, e0 and c are above 0. a and eg are not negative. c is less than twice e0. eps_inf is finite. Use one energy unit. Absorption is zero at and below eg.
Returns: Hash reference {re, im}: relative permittivity. Errors: InvalidInput for a domain error. NoValue if a result is not finite.

    my $eps = tauc_lorentz( 1, 2, 3, 4, 0.5, 1 );

=head2 tauc_lorentz_f32

C<tauc_lorentz_f32> is the single precision form of L</tauc_lorentz>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $eps = tauc_lorentz_f32( 1, 2, 3, 4, 0.5, 1 );>.

=head2 lorentz

C<lorentz>: Tells you how a material with bound electrons answers light of one frequency. Use it for glasses and crystals that have absorption bands.
Call: C<lorentz( $omega, $eps_inf, $oscillators )>. C<omega> (Number, one frequency unit): the frequency. Finite and greater than 0. C<eps_inf> (Number, none): the permittivity at very high frequency. Any finite number. C<oscillators> (Array reference (flat), formula units): rows of C<[strength, resonance frequency, damping]>. The strength is finite. The other two are finite and not negative.
Returns: Hash reference C<{ re, im }>. The complex relative permittivity. C<re> is the real part. C<im> is the imaginary part. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

    my $eps = lorentz( 2, 1, [ 1, 3, 0.1 ] );

=head2 lorentz_f32

C<lorentz_f32> is the single precision form of L</lorentz>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $eps = lorentz_f32( 2, 1, [ 1, 3, 0.1 ] );>.

=head2 drude_lorentz

C<drude_lorentz>: Tells you how a metal answers light of one frequency, with free electrons and bound electrons together. Use it for metals with absorption bands.
Call: C<drude_lorentz( $omega, $omega_p, $f0, $gamma0, $oscillators )>. C<omega> (Number, one frequency unit): the frequency. Finite and greater than 0. C<omega_p> (Number, same frequency unit): the plasma frequency. Finite, not negative. C<f0> (Number, none): the strength of the free-electron term. Finite, not negative. C<gamma0> (Number, same frequency unit): the damping of that term. Finite, not negative. C<oscillators> (Array reference (flat), formula units): rows of C<[strength, resonance frequency, damping]>. The strength is finite. The other two are finite and not negative.
Returns: Hash reference C<{ re, im }>. The complex relative permittivity. C<re> is the real part. C<im> is the imaginary part. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. An input breaks its rule; the frequency is at an undamped resonance; or a result is not finite.

    my $eps = drude_lorentz( 2, 9, 1, 0.1, [ 1, 3, 0.1 ] );

=head2 drude_lorentz_f32

C<drude_lorentz_f32> is the single precision form of L</drude_lorentz>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $eps = drude_lorentz_f32( 2, 9, 1, 0.1, [ 1, 3, 0.1 ] );>.

=head2 polynomial

C<polynomial>: Tells you the refractive index when the material is given as a power series. Use it for formula 3 of the database.
Call: C<polynomial( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): a constant offset. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[coefficient, power]> pairs. Both are finite.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

    my $n = polynomial( 2, 1.5, [ 0.04, -2 ] );

=head2 polynomial_f32

C<polynomial_f32> is the single precision form of L</polynomial>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = polynomial_f32( 2, 1.5, [ 0.04, -2 ] );>.

=head2 polynomial_derivatives

C<polynomial_derivatives>: Calculates the polynomial index and its first two wavelength derivatives.
Call: C<polynomial_derivatives( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): a constant offset. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[coefficient, power]> pairs. Both are finite.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; or the sum is not above 0.

    my $n = polynomial_derivatives( 2, 1.5, [ 0.04, -2 ] );

=head2 polynomial_derivatives_f32

C<polynomial_derivatives_f32> is the single precision form of L</polynomial_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = polynomial_derivatives_f32( 2, 1.5, [ 0.04, -2 ] );>.

=head2 sellmeier

C<sellmeier>: Tells you the refractive index of a glass or crystal at one wavelength, when you have its Sellmeier numbers. Use it for materials that publish Sellmeier fits.
Call: C<sellmeier( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): a constant offset. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[b, c]> pairs. C<b> is the strength (any finite number). C<c> is the resonance, in the unit of the wavelength squared (finite, not negative).
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a C<c> is negative; the wavelength equals the root of a C<c>; or the sum has no real square root.

    my $n = sellmeier( 2, 0, [ 1.25, 1 ] );

=head2 sellmeier_f32

C<sellmeier_f32> is the single precision form of L</sellmeier>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = sellmeier_f32( 2, 0, [ 1.25, 1 ] );>.

=head2 sellmeier2

C<sellmeier2>: Tells you the refractive index at one wavelength for the second Sellmeier form. Use it when the database lists formula 2 for the material.
Call: C<sellmeier2( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): a constant offset. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[b, c]> pairs. Both numbers are finite. A negative C<c> is allowed.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a term has a zero denominator; or the sum has no real square root.

    my $n = sellmeier2( 2, 0, [ 1.25, 1 ] );

=head2 sellmeier2_f32

C<sellmeier2_f32> is the single precision form of L</sellmeier2>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = sellmeier2_f32( 2, 0, [ 1.25, 1 ] );>.

=head2 sellmeier_derivatives

C<sellmeier_derivatives>: Tells you the refractive index and how fast it changes with the wavelength, in one call. Use it when you need the index and its slope, for example for the group index.
Call: C<sellmeier_derivatives( $lambda, $a, $terms )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<a> (Number, none): a constant offset. Any finite number. C<terms> (Array reference (flat), formula units): a list of C<[b, c]> pairs. C<b> is finite. C<c> is finite and not negative.
Returns: Array reference C<[n, dn, d2n]>. Three numbers: the index, its first derivative and its second derivative. The derivatives use the inverse of the wavelength unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient is not finite; a C<c> is negative; the wavelength equals the root of a C<c>; the sum has no real square root; or a derivative is not finite.

    my ( $n, $dn, $d2n ) = @{ sellmeier_derivatives( 2, 0, [ 1.25, 1 ] ) };

=head2 sellmeier_derivatives_f32

C<sellmeier_derivatives_f32> is the single precision form of L</sellmeier_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my ( $n, $dn, $d2n ) = @{ sellmeier_derivatives_f32( 2, 0, [ 1.25, 1 ] ) };>.

=head2 formula4

C<formula4>: Tells you the refractive index for formula 4 of the database. Use it when a material lists 17 numbers for that formula.
Call: C<formula4( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 17 coefficients. Each is finite. The 4th and the 8th are also not negative.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

    my $n = formula4( 2, [ 1.2, 0.5, 0.1, 0.5, 0.3, 0.2, 0.4, 0.3, (0) x 9 ] );

=head2 formula4_f32

C<formula4_f32> is the single precision form of L</formula4>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = formula4_f32( 2, [ 1.2, 0.5, 0.1, 0.5, 0.3, 0.2, 0.4, 0.3, (0) x 9 ] );>.

=head2 formula4_derivatives

C<formula4_derivatives>: Calculates the formula4 index and its first two wavelength derivatives.
Call: C<formula4_derivatives( $lambda, $c )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<c> (Array reference (flat), formula units): 17 coefficients. Each is finite. The 4th and the 8th are also not negative.
Returns: Array reference [n, dn/dlambda, d2n/dlambda2]. Derivatives use inverse wavelength units. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. A wavelength is not finite or not above 0; a coefficient breaks its rule; a term is at a pole; or the sum is not above 0.

    my $n = formula4_derivatives( 2, [ 1.2, 0.5, 0.1, 0.5, 0.3, 0.2, 0.4, 0.3, (0) x 9 ] );

=head2 formula4_derivatives_f32

C<formula4_derivatives_f32> is the single precision form of L</formula4_derivatives>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = formula4_derivatives_f32( 2, [ 1.2, 0.5, 0.1, 0.5, 0.3, 0.2, 0.4, 0.3, (0) x 9 ] );>.

=head2 evaluate

C<evaluate>: Tells you the refractive index for any of the nine database formulas, when you know the formula number. Use it when you read the formula type from a data file.
Call: C<evaluate( $formula, $coefficients, $lambda )>. C<formula> (Integer, none): the formula number, from 1 to 9. C<coefficients> (Array reference (flat), formula units): the list C<C1>, C<C2> and so on. Use at most 17 finite numbers. Missing numbers count as 0. Follow the input rules of the selected formula. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. The formula number is not 1 to 9; there are more than 17 coefficients; or the chosen formula fails for its own reasons.

    my $n = evaluate( 1, [ 0, 1.25, 1 ], 2 );

=head2 evaluate_f32

C<evaluate_f32> is the single precision form of L</evaluate>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = evaluate_f32( 1, [ 0, 1.25, 1 ], 2 );>.

=head2 material

C<material>: Gives you one of the 13 built-in material records by its place in the list. Use it to step through all records.
Call: C<material( $index )>. C<index> (Integer, none): the place in the list, from 0 to 12. none beyond the meaning.
Returns: Material hash reference or C<undef>. The record, or nothing when the place does not exist. The hash has the fields C<name> (text), C<formula> (formula number 1 to 9), C<coefficients> (array reference of numbers), C<range_um> (array reference with the lowest and highest wavelength in um) and C<references> (text). C<undef> means that no record matches. Errors: It never fails. It gives nothing for an index of 13 or more. A wrong number of arguments or a bad array shape throws an ordinary Perl error.

    my $m = material(0);

=head2 material_f32

C<material_f32> is the single precision form of L</material>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $m = material_f32(0);>.

=head2 find

C<find>: Gives you a built-in material record by its name. Use it when you know the name.
Call: C<find( $text )>. C<name> (String, text): the exact name of the record. Capital letters and spaces count.
Returns: Material hash reference or C<undef>. The record, or nothing when the name is not in the table. The hash has the fields C<name> (text), C<formula> (formula number 1 to 9), C<coefficients> (array reference of numbers), C<range_um> (array reference with the lowest and highest wavelength in um) and C<references> (text). C<undef> means that no record matches. Errors: It never fails. It gives nothing for an unknown name. A wrong number of arguments or a bad array shape throws an ordinary Perl error.

    my $m = find('silicon');

=head2 find_f32

C<find_f32> is the single precision form of L</find>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $m = find_f32('silicon');>.

=head2 refractive_index

C<refractive_index>: Tells you the refractive index of a built-in material at one wavelength. Use it when you want a number for a known material and no setup.
Call: C<refractive_index( $material, $lambda_um )>. C<material> (Material hash reference, um (range)): a record from C<find> or C<material>. C<lambda_um> (Number, um): the wavelength, in micrometres (um). Finite and inside the range of the record.
Returns: Number. The refractive index, a number without a unit. Errors: InvalidInput for a domain error. NoValue when valid inputs have no value or a result is not finite. The wavelength is not finite or is outside the range of the record; or the formula of the record fails.

    my $n = refractive_index( find('fused_silica'), 0.55 );

=head2 refractive_index_f32

C<refractive_index_f32> is the single precision form of L</refractive_index>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $n = refractive_index_f32( find('fused_silica'), 0.55 );>.

=head2 interpolate_nk

C<interpolate_nk>: Tells you the refractive index and the absorption of a material at one wavelength, when you have a table of measured values. Use it for measured data.
Call: C<interpolate_nk( $lambda, $table )>. C<lambda> (Number, um): the wavelength of the light, in micrometres (um). Finite and greater than 0. C<table> (Array reference (flat), um, none, none): rows of C<[wavelength, n, k]>. The wavelength is above 0 and rises from row to row. C<n> and C<k> are finite and not negative. There are at least 2 rows. The wavelength is in the range of the table.
Returns: Hash reference C<{ re, im }>. A complex number: C<n> (the real part) and C<k> (the imaginary part). C<re> is the real part. C<im> is the imaginary part. Errors: InvalidInput for a domain or text format error.

    my $nk = interpolate_nk( 1.5, [ 1, 1.5, 0.01, 2, 1.6, 0.02 ] );

=head2 interpolate_nk_f32

C<interpolate_nk_f32> is the single precision form of L</interpolate_nk>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $nk = interpolate_nk_f32( 1.5, [ 1, 1.5, 0.01, 2, 1.6, 0.02 ] );>.

=head2 kk_eps1

C<kk_eps1>: Calculates real permittivity from a finite table of imaginary permittivity.
Call: C<kk_eps1( $energy, $eps_inf, $table )>. energy is finite and above 0. eps_inf is finite. table holds at least two [energy, eps2] rows. Energies are finite, positive and strictly increasing. eps2 is finite and not negative. All energies use one unit. A nonzero endpoint at the requested energy gives NoValue.
Returns: Number: real relative permittivity. Errors: InvalidInput for a domain error. NoValue if a result is not finite.

    my $eps1 = kk_eps1( 1.5, 1, [ 0.5, 0.1, 1.5, 0.2, 2.5, 0.1 ] );

=head2 kk_eps1_f32

C<kk_eps1_f32> is the single precision form of L</kk_eps1>. Use the same call, domains, units, return structure and errors. Floating point inputs and results use f32, except material records stay f64. Example: C<my $eps1 = kk_eps1_f32( 1.5, 1, [ 0.5, 0.1, 1.5, 0.2, 2.5, 0.1 ] );>.

=head1 ERRORS

All error classes derive from L<Math::RiceMath::MaterialsOptical::Error>. The full class prefix below is C<Math::RiceMath::MaterialsOptical::Error::>. C<InvalidInput> means an argument breaks a rule; C<field> names it. C<NoValue> means valid inputs have no value, such as a pole or no real root. C<NullPointer>, C<Panic> and C<UnknownError> mean an internal fault. Report these faults through L</SUPPORT>. C<LibraryNotFound> means the native library file is missing. Set C<RICEMATH_MATOPTICAL_LIB> to an existing file.

Each object has C<status> (the full C status), C<kind> (its low byte), C<kind_name> (text), C<field> (the failed argument), and C<reason> (the cause). C<position> is the zero-based C argument position, or C<undef>. The C call counts array lengths as separate arguments. C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> return numeric details, or C<undef> when the detail is absent. C<LibraryNotFound> has only C<kind_name> and C<reason>. Its other accessors return C<undef>. C<message> and string conversion return the reason, or the kind name. The class method C<throw(%fields)> raises an error object. Wrong argument counts and array shapes throw ordinary Perl errors. An FFI load failure can pass on an L<FFI::Platypus> error.

Catch a call with C<eval> and save C<$@> at once:

    my $n = eval { Math::RiceMath::MaterialsOptical::photon_energy_ev(0) };
    my $error = $@;
    if ($error) {
        die $error if !ref $error
            || !$error->isa('Math::RiceMath::MaterialsOptical::Error::InvalidInput');
        print $error->field, ": ", $error->reason, "\n";
    }

=head1 NUMBER TYPES AND ACCURACY

Plain function names use f64 (double precision). The C<_f32> forms round numeric inputs to f32, calculate in f32, and return the f32 result as a Perl number. Material coefficients and ranges stay f64 in both forms. Formula numbers, record indices and output capacities are Perl integers. Flat arrays hold plain numbers, not row references. Strings are passed as UTF-8 text with an explicit byte length. Complex values use C<{re, im}> hashes.

The Perl results have the same bits as the Rust core at the same precision. Checks compare results with 200-bit references, a second calculation, and NumPy or SciPy results. The fixture bound is C<|y - o| E<lt>= k * (eps * scale + tiny)>. Here C<o> is the reference and C<eps> is the rounding step. Each fixture row sets C<k> and C<scale>. The reported largest scaled error is 4.258 for Brendel-Bormann in f64 and 2.439 in f32, in units of C<eps * scale + tiny>. These checks cover fixture inputs and formula accuracy. They do not establish how well a material fit describes a real sample.

=head1 SEE ALSO

L<Math::RiceMath::MaterialsOptical::Error>, L<Math::RiceMath::MaterialsOptical::FFI>, L<Math::RiceMath>, L<https://github.com/ricemath/ricemath-materials-optical/blob/HEAD/docs/perl.md>, and L<https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-materials-optical/issues>. Read the CPAN documentation at L<https://metacpan.org/pod/Math::RiceMath::MaterialsOptical>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under C<MIT OR Apache-2.0>, at your option. See the distribution's F<LICENSE> file. L<https://justanyone.com> is the home page of Kevin J. Rice.

=cut
