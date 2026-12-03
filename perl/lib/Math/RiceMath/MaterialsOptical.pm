package Math::RiceMath::MaterialsOptical;

use strict;
use warnings;

use Carp qw(croak);
use Exporter 'import';
use FFI::Platypus::Buffer                 qw(scalar_to_buffer buffer_to_scalar);
use Math::RiceMath::MaterialsOptical::FFI qw(ffi record_type throw_detail);

our $VERSION = '0.1.0';

# name, argument list (name*N slice of N-wide rows, name=N fixed array, text, out = row capacity),
# kind of the output. The C name is rm_materialsoptical_<name>, with _f32 for the twin.
my @TABLE = (
    [ 'brendel_bormann',           'omega omega_p f0 gamma0 oscillators*4', 'complex' ],
    [ 'cauchy',                    'lambda a terms*2',                      'real' ],
    [ 'conrady',                   'lambda a b c',                          'real' ],
    [ 'herzberger',                'lambda c=6',                            'real' ],
    [ 'cauchy_derivatives',        'lambda a terms*2',                      'd3' ],
    [ 'conrady_derivatives',       'lambda a b c',                          'd3' ],
    [ 'herzberger_derivatives',    'lambda c=6',                            'd3' ],
    [ 'group_index',               'lambda n dn_dlambda',                   'real' ],
    [ 'group_velocity_dispersion', 'lambda d2n_dlambda2',                   'real' ],
    [ 'dispersion_parameter',      'lambda d2n_dlambda2',                   'real' ],
    [ 'abbe_number',               'n_d n_f n_c',                           'real' ],
    [ 'gas',                       'lambda a terms*2',                      'real' ],
    [ 'retro',                     'lambda c=4',                            'real' ],
    [ 'exotic',                    'lambda c=6',                            'real' ],
    [ 'gas_derivatives',           'lambda a terms*2',                      'd3' ],
    [ 'retro_derivatives',         'lambda c=4',                            'd3' ],
    [ 'exotic_derivatives',        'lambda c=6',                            'd3' ],
    [ 'parse_formula',             'text',                                  'formula' ],
    [ 'parse_tabulated',           'text out',                              'rows' ],
);

our @EXPORT_OK = map { ( $_->[0], $_->[0] . '_f32' ) } @TABLE;

sub _buffer {
    my ( $ctx, $bytes ) = @_;
    push @{ $ctx->{bufs} }, $bytes;
    my ($ptr) = scalar_to_buffer( $ctx->{bufs}[-1] );
    return $ptr;
}

sub _pack {
    my ( $f32, @values ) = @_;
    return pack( ( $f32 ? 'f' : 'd' ) . q{*}, @values ) . "\0";
}

sub _marshal {
    my ( $ctx, $f32, $arg, $value ) = @_;
    my ( $kind, $width ) = @{$arg}[ 1, 2 ];
    return $value if $kind eq 'real';
    if ( $kind eq 'text' ) {
        my $text = "$value";
        utf8::encode($text) if utf8::is_utf8($text);
        return ( _buffer( $ctx, $text . "\0" ), length $text );
    }
    if ( $kind eq 'out' ) {
        my $ptr = _buffer( $ctx, "\0" x ( $value * 3 * ( $f32 ? 4 : 8 ) + 1 ) );
        $ctx->{rows_at} = $#{ $ctx->{bufs} };
        return ( $ptr, $value );
    }
    my @flat = @{$value};
    croak "$arg->[0]: need $width values per row" if @flat % $width;
    croak "$arg->[0]: need $width values"         if $kind eq 'fixed' && @flat != $width;
    my @ptr = ( _buffer( $ctx, _pack( $f32, @flat ) ) );
    return $kind eq 'fixed' ? @ptr : ( @ptr, scalar(@flat) / $width );
}

sub _out_args {
    my ( $ctx, $f32, $kind ) = @_;
    my $sfx = $f32 ? '_f32' : q{};
    if ( $kind eq 'complex' || $kind eq 'formula' ) {
        my $class = 'Math::RiceMath::MaterialsOptical::FFI::' . ucfirst($kind) . $sfx;
        $ctx->{out} = $class->new;
        return $ctx->{out};
    }
    my $size = $kind eq 'd3' ? 3 * ( $f32 ? 4 : 8 ) : 8;
    my $ptr  = _buffer( $ctx, "\0" x ( $size + 1 ) );
    $ctx->{out} = \$ctx->{bufs}[-1];
    return $ptr;
}

sub _formula {
    my ( $f32, $rec ) = @_;
    my $refs
        = $rec->references_len ? buffer_to_scalar( $rec->references, $rec->references_len ) : q{};
    return {
        formula      => $rec->formula,
        range_um     => [ @{ $rec->range_um } ],
        coefficients => [ @{ $rec->coefficients } ],
        count        => $rec->count,
        references   => $refs,
    };
}

sub _result {
    my ( $ctx, $f32, $kind ) = @_;
    my $fmt = $f32 ? 'f' : 'd';
    my $out = $ctx->{out};
    return { re => $out->re, im => $out->im } if $kind eq 'complex';
    return _formula( $f32, $out )             if $kind eq 'formula';
    return [ unpack "${fmt}3", ${$out} ]      if $kind eq 'd3';
    return unpack( $fmt, ${$out} )            if $kind eq 'real';
    my ($written) = unpack 'Q', ${$out};
    my @flat = unpack "${fmt}*", $ctx->{bufs}[ $ctx->{rows_at} ];
    return [ map { [ @flat[ 3 * $_ .. 3 * $_ + 2 ] ] } 0 .. $written - 1 ];
}

sub _types {
    my ( $f32, $args, $out ) = @_;
    my %of = (
        real  => [ $f32 ? 'float' : 'double' ],
        slice => [ 'opaque', 'size_t' ],
        fixed => ['opaque'],
        text  => [ 'opaque', 'size_t' ],
        out   => [ 'opaque', 'size_t' ],
    );
    my %out_type = (
        complex => [ record_type( $f32 ? 'Complex_f32' : 'Complex' ) ],
        formula => [ record_type( $f32 ? 'Formula_f32' : 'Formula' ) ],
    );
    return (
        ( map { @{ $of{ $_->[1] } } } @{$args} ),
        @{ $out_type{$out} || ['opaque'] },
        record_type('Detail')
    );
}

sub _parse_args {
    my ($list) = @_;
    my @args;
    for my $word ( split q{ }, $list ) {
        if    ( $word =~ m{\A(\w+)[*](\d+)\z}smx )  { push @args, [ $1,    'slice', $2 ] }
        elsif ( $word =~ m{\A(\w+)=(\d+)\z}smx )    { push @args, [ $1,    'fixed', $2 ] }
        elsif ( $word eq 'text' || $word eq 'out' ) { push @args, [ $word, $word, 0 ] }
        else                                        { push @args, [ $word, 'real', 0 ] }
    }
    return @args;
}

sub _make_sub {
    my ( $name, $list, $out, $f32 ) = @_;
    my @args  = _parse_args($list);
    my $cname = 'rm_materialsoptical_' . $name . ( $f32 ? '_f32' : q{} );
    my $call  = ffi()->function( $cname => [ _types( $f32, \@args, $out ) ] => 'sint32' );
    return sub {
        my @in = @_;
        croak "$name: expected " . scalar(@args) . ' arguments' if @in != @args;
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

Math::RiceMath::MaterialsOptical - optical materials functions over the C library

=head1 SYNOPSIS

    use Math::RiceMath::MaterialsOptical qw(cauchy);
    my $n = cauchy( 0.5, 1.5, [ 0.004, -2.0 ] );

=head1 DESCRIPTION

This module binds the C library of the ricemath-materials-optical crate with
L<FFI::Platypus>. Each function has an C<_f32> twin that works in single precision.
A slice argument is an array ref of the flat values (rows of 2 or 4 numbers), a
fixed array is an array ref of 4 or 6 numbers. A scalar result is a number, a complex
result is a hash ref with C<re> and C<im>, and a derivatives result is an array ref
C<[n, dn, d2n]>.

=head1 FUNCTIONS

=over 4

=item brendel_bormann(omega, omega_p, f0, gamma0, oscillators)

=item brendel_bormann_f32(omega, omega_p, f0, gamma0, oscillators)

=item cauchy(lambda, a, terms)

=item cauchy_f32(lambda, a, terms)

=item conrady(lambda, a, b, c)

=item conrady_f32(lambda, a, b, c)

=item herzberger(lambda, c)

=item herzberger_f32(lambda, c)

=item cauchy_derivatives(lambda, a, terms)

=item cauchy_derivatives_f32(lambda, a, terms)

=item conrady_derivatives(lambda, a, b, c)

=item conrady_derivatives_f32(lambda, a, b, c)

=item herzberger_derivatives(lambda, c)

=item herzberger_derivatives_f32(lambda, c)

=item group_index(lambda, n, dn_dlambda)

=item group_index_f32(lambda, n, dn_dlambda)

=item group_velocity_dispersion(lambda, d2n_dlambda2)

=item group_velocity_dispersion_f32(lambda, d2n_dlambda2)

=item dispersion_parameter(lambda, d2n_dlambda2)

=item dispersion_parameter_f32(lambda, d2n_dlambda2)

=item abbe_number(n_d, n_f, n_c)

=item abbe_number_f32(n_d, n_f, n_c)

=item gas(lambda, a, terms)

=item gas_f32(lambda, a, terms)

=item retro(lambda, c)

=item retro_f32(lambda, c)

=item exotic(lambda, c)

=item exotic_f32(lambda, c)

=item gas_derivatives(lambda, a, terms)

=item gas_derivatives_f32(lambda, a, terms)

=item retro_derivatives(lambda, c)

=item retro_derivatives_f32(lambda, c)

=item exotic_derivatives(lambda, c)

=item exotic_derivatives_f32(lambda, c)

=item parse_formula(text)

Returns a hash ref: C<formula>, C<range_um>, C<coefficients>, C<count>, C<references>.

=item parse_formula_f32(text)

=item parse_tabulated(text, out)

C<out> is the row capacity. Returns an array ref of C<[wavelength, n, k]> rows.

=item parse_tabulated_f32(text, out)

=back

=head1 ERRORS

A non-zero code of the C library is thrown as an object of a subclass of
L<Math::RiceMath::MaterialsOptical::Error>: C<InvalidInput>, C<NoValue>,
C<NullPointer>, C<Panic> or C<UnknownError>. The object holds the C detail
(C<field>, C<reason>, C<position> and the numbers that C<set> marks).
A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
