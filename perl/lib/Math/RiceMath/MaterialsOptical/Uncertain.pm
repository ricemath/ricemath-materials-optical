package Math::RiceMath::MaterialsOptical::Uncertain;
use strict;
use warnings;
use Carp                                  qw(carp croak);
use Scalar::Util                          qw(blessed looks_like_number);
use FFI::Platypus::Buffer                 qw(scalar_to_buffer);
use Math::RiceMath::MaterialsOptical::FFI qw(ffi record_type throw_detail);
use Math::RiceMath::MaterialsOptical::Error;
our $VERSION = 'v0.1.2';
my $ERR      = 'Math::RiceMath::MaterialsOptical::Error';
my %FUNCTION = ();

# Name, real input names (plain order, material excluded), output names.
my @SPEC = (
    [ 'absorption_coefficient',        'k lambda',                    'value' ],
    [ 'extinction_coefficient',        'alpha lambda',                'value' ],
    [ 'photon_energy_ev',              'lambda_um',                   'value' ],
    [ 'wavelength_um',                 'energy_ev',                   'value' ],
    [ 'wavenumber_per_cm',             'lambda_um',                   'value' ],
    [ 'wavelength_from_wavenumber_um', 'wavenumber_per_cm',           'value' ],
    [ 'frequency_thz',                 'lambda_um',                   'value' ],
    [ 'wavelength_from_frequency_um',  'frequency_thz',               'value' ],
    [ 'nk_from_permittivity',          'eps_re eps_im',               're im' ],
    [ 'permittivity_from_nk',          'n k',                         're im' ],
    [ 'drude',                         'omega eps_inf omega_p gamma', 're im' ],
    [ 'tauc_lorentz',                  'energy eps_inf a e0 c eg',    're im' ],
    [ 'conrady',                       'lambda a b c',                'value' ],
    [ 'conrady_derivatives',           'lambda a b c',                'n dn d2n' ],
    [ 'group_index',                   'lambda n dn_dlambda',         'value' ],
    [ 'group_velocity_dispersion',     'lambda d2n_dlambda2',         'value' ],
    [ 'dispersion_parameter',          'lambda d2n_dlambda2',         'value' ],
    [ 'abbe_number',                   'n_d n_f n_c',                 'value' ],
    [ 'refractive_index',              'lambda_um',                   'value' ],
);
my %SPEC
    = map { $_->[0] => { inputs => [ split q{ }, $_->[1] ], outputs => [ split q{ }, $_->[2] ] } }
    @SPEC;

sub names {
    return map { $_->[0] } @SPEC;
}

# Positions of the real inputs in the plain argument list (refractive_index has the material first).
sub positions {
    my ($name) = @_;
    my $count = @{ $SPEC{$name}{inputs} };
    return $name eq 'refractive_index' ? ( 1 .. $count ) : ( 0 .. $count - 1 );
}

sub _fail {
    my ( $status, $field, $reason ) = @_;
    return $ERR->throw(
        status    => $status,
        kind_name => ( $status == 1 ? 'invalid_input' : 'no_value' ),
        field     => $field,
        reason    => $reason
    );
}

# One measured record: std_dev must be given, a number, finite and not negative.
sub _record {
    my ( $name, $input, $rec ) = @_;
    _fail( 1, 'std_dev', "$name: $input has no std_dev" ) if !defined $rec->{std_dev};
    _fail( 1, 'std_dev', "$name: std_dev of $input is not a number" )
        if !looks_like_number( $rec->{std_dev} );
    _fail( 1, 'value', "$name: value of $input is not a number" )
        if !defined $rec->{value} || !looks_like_number( $rec->{value} );
    my $sigma = $rec->{std_dev} + 0;
    _fail( 1, 'std_dev', "$name: std_dev of $input must be finite and not negative" )
        if $sigma != $sigma || $sigma < 0 || $sigma == 9**9**9;
    return ( $rec->{value} + 0, $sigma );
}

sub _inputs {
    my ( $name, $spec, @in ) = @_;
    my ( @value, @sigma );
    for my $i ( 0 .. $#in ) {
        my ( $x, $input ) = ( $in[$i], $spec->{inputs}[$i] );
        croak "$name: $input is an Uncertain object; its correlations would be lost. "
            . 'Pass { value => ..., std_dev => ... } records, or use the gradient output.'
            if blessed $x;
        croak "$name: $input must be a number or a { value, std_dev } record"
            if ref $x && ref $x ne 'HASH';
        croak "$name: $input is not a number" if !ref $x && !looks_like_number($x);
        my ( $v, $s ) = ref $x ? _record( $name, $input, $x ) : ( $x + 0, 0 );
        push @value, $v;
        push @sigma, $s;
    }
    return ( \@value, \@sigma );
}

sub _function {
    my ( $name, $has_material ) = @_;
    return $FUNCTION{$name} ||= ffi()->function(
        "rm_materials_optical_${name}_propagate" => [
            ( $has_material ? record_type('Material') : () ),
            ('opaque') x 7,
            record_type('Detail')
        ] => 'sint32'
    );
}

sub _buf {
    my ( $keep, $bytes ) = @_;
    push @{$keep}, $bytes;
    my ($ptr) = scalar_to_buffer( $keep->[-1] );
    return $ptr;
}

# Returns (flag hash or undef, reason): undef flag means the output is unavailable.
sub _note {
    my ( $name, $spec, $note, $out ) = @_;
    my $kind  = $note & 255;
    my $input = $spec->{inputs}[ ( $note >> 8 ) - 1 ] // 'an input';
    return ( undef, "no finite single linear uncertainty (input $input)" ) if $kind == 2;
    return ( {},    undef )                                                if !$kind;
    carp
        "near_limit: $name output $out: two standard deviations of input $input cross a limit or seam";
    return ( { kind => 'near_limit', input => $input, output => $out }, undef );
}

# Calls the shared independent-input propagation and returns the measured result.
# $material is the borrowed C material record for refractive_index, else undef.
sub call {
    my ( $name, $keep, $material, @in ) = @_;
    my $spec = $SPEC{$name} or croak "$name: no measured call";
    my ( $value, $sigma ) = _inputs( $name, $spec, @in );
    my ( $n, $k )         = ( scalar @{$value}, scalar @{ $spec->{outputs} } );
    my @args = (
        _buf( $keep, pack 'd*', @{$value} ),
        _buf( $keep, pack 'd*', @{$sigma} ),
        undef,
        _buf( $keep, "\0" x ( 8 * $k ) ),
        _buf( $keep, "\0" x ( 8 * $k ) ),
        _buf( $keep, "\0" x ( 4 * $k ) ),
        _buf( $keep, "\0" x ( 8 * $k * $n ) )
    );
    my $detail = Math::RiceMath::MaterialsOptical::FFI::Detail->new;
    my $code   = _function( $name, defined $material )
        ->call( ( defined $material ? $material : () ), @args, $detail );
    throw_detail( $code, $detail ) if $code;
    return _collect( $name, $spec, [ @{$keep}[ -4 .. -1 ] ] );
}

sub _collect {
    my ( $name, $spec, $raw ) = @_;
    my ( $val, $sd, $note, $grad ) = @{$raw};
    my @val   = unpack 'd*', $val;
    my @sd    = unpack 'd*', $sd;
    my @note  = unpack 'l*', $note;
    my @grad  = unpack 'd*', $grad;
    my $width = @grad / @val;
    my ( %result, %gone, @warn );

    for my $i ( 0 .. $#val ) {
        my $out = $spec->{outputs}[$i];
        my ( $flag, $reason ) = _note( $name, $spec, $note[$i], $out );
        if ( !$flag ) { $gone{$out} = $reason; $result{$out} = undef; next; }
        push @warn, $flag if %{$flag};
        my @row = @grad[ $i * $width .. ( $i + 1 ) * $width - 1 ];
        $result{$out} = { value => $val[$i], std_dev => $sd[$i], gradient => \@row };
    }
    my $why = join q{; }, map {"$_: $gone{$_}"} sort keys %gone;
    _fail( 2, q{}, "$name: no output has a usable uncertainty ($why)" ) if keys %gone == @val;
    return { %{ $result{value} }, warnings => \@warn, unavailable => \%gone } if @val == 1;
    return { %result, warnings => \@warn, unavailable => \%gone };
}
1;
__END__

=head1 NAME

Math::RiceMath::MaterialsOptical::Uncertain - internal measured-record calls

=cut
