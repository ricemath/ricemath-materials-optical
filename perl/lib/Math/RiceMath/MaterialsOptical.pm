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

sub _marshal {
    my ( $ctx, $f32, $arg, $value ) = @_;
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
    croak "$arg: need $width values per row" if @flat % $width;
    croak "$arg: need $width values"         if $kind eq '=' && @flat != $width;
    my @ptr = ( _buffer( $ctx, pack( ( $f32 ? 'f*' : 'd*' ), @flat ) . "\0" ) );
    return $kind eq '=' ? @ptr : ( @ptr, scalar(@flat) / $width );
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
    my ($rec) = @_;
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
    return _formula($out)             if $kind eq 'formula';
    return [ unpack "${fmt}3", ${$out} ]      if $kind eq 'd3';
    return unpack( $fmt, ${$out} )            if $kind eq 'real';
    my ($written) = unpack 'Q', ${$out};
    my @flat = unpack "${fmt}*", $ctx->{bufs}[ $ctx->{rows_at} ];
    return [ map { [ @flat[ 3 * $_ .. 3 * $_ + 2 ] ] } 0 .. $written - 1 ];
}

sub _types {
    my ( $f32, $args, $out ) = @_;
    my $real = $f32 ? 'float' : 'double';
    my @in = map {
        /[*]|\A(?:text|out)\z/smx ? ( 'opaque', 'size_t' )
            : /=/smx ? 'opaque' : $real
    } @{$args};
    my $result = $out eq 'complex' || $out eq 'formula'
        ? record_type( ucfirst($out) . ( $f32 ? '_f32' : q{} ) ) : 'opaque';
    return ( @in, $result, record_type('Detail') );
}

sub _make_sub {
    my ( $name, $list, $out, $f32 ) = @_;
    my @args  = split q{ }, $list;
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

=head1 DESCRIPTION

FFI::Platypus bindings. Slices are flat array refs (rows of 2 or 4); fixed arrays
have 4 or 6 values. Results are numbers, complex C<{re, im}> hashes or derivative
C<[n, dn, d2n]> arrays. Each function below has an C<_f32> twin.

=head1 FUNCTIONS

C<brendel_bormann>, C<brendel_bormann_f32>: (omega, omega_p, f0, gamma0, oscillators)

C<cauchy>, C<cauchy_f32>: (lambda, a, terms)

C<conrady>, C<conrady_f32>: (lambda, a, b, c)

C<herzberger>, C<herzberger_f32>: (lambda, c)

C<cauchy_derivatives>, C<cauchy_derivatives_f32>: (lambda, a, terms)

C<conrady_derivatives>, C<conrady_derivatives_f32>: (lambda, a, b, c)

C<herzberger_derivatives>, C<herzberger_derivatives_f32>: (lambda, c)

C<group_index>, C<group_index_f32>: (lambda, n, dn_dlambda)

C<group_velocity_dispersion>, C<group_velocity_dispersion_f32>: (lambda, d2n_dlambda2)

C<dispersion_parameter>, C<dispersion_parameter_f32>: (lambda, d2n_dlambda2)

C<abbe_number>, C<abbe_number_f32>: (n_d, n_f, n_c)

C<gas>, C<gas_f32>: (lambda, a, terms)

C<retro>, C<retro_f32>: (lambda, c)

C<exotic>, C<exotic_f32>: (lambda, c)

C<gas_derivatives>, C<gas_derivatives_f32>: (lambda, a, terms)

C<retro_derivatives>, C<retro_derivatives_f32>: (lambda, c)

C<exotic_derivatives>, C<exotic_derivatives_f32>: (lambda, c)

C<parse_formula>, C<parse_formula_f32>: (text)

C<parse_tabulated>, C<parse_tabulated_f32>: (text, out)


C<parse_formula> returns C<formula>, C<range_um>, C<coefficients>, C<count>
and C<references> in a hash ref. C<parse_tabulated> takes a row capacity
C<out> and returns an array ref of C<[wavelength, n, k]> rows.

=head1 ERRORS

A non-zero code of the C library is thrown as an object of a subclass of
L<Math::RiceMath::MaterialsOptical::Error>: C<InvalidInput>, C<NoValue>,
C<NullPointer>, C<Panic> or C<UnknownError>. The object holds the C detail
(C<field>, C<reason>, C<position> and the numbers that C<set> marks).
A missing library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

=cut
