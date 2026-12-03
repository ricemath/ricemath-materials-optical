package Math::RiceMath::MaterialsOptical::Error;
use strict;
use warnings;
use Carp qw(croak);
use overload q{""} => \&message, fallback => 1;
our $VERSION = '0.1.0';
my @FIELDS = qw(status kind kind_name field reason position
    expected found index expected_value found_value);
my %CLASS_OF = ( 1 => 'InvalidInput', 2 => 'NoValue', 3 => 'NullPointer', 4 => 'Panic' );

sub throw {
    my ( $class, %args ) = @_;
    croak bless \%args, $class;
}

sub throw_status {
    my ( $class, %args ) = @_;
    my $kind = $args{status} & 255;
    my $pos  = $args{status} >> 8;
    my $name = $CLASS_OF{$kind} || 'UnknownError';
    $args{kind}     = $kind;
    $args{position} = $pos ? $pos - 1 : undef;
    my $target = "${class}::${name}";
    return $target->throw(%args);
}

sub message {
    my ($self) = @_;
    return join q{: }, grep { defined && length } @{$self}{qw(kind_name field reason)};
}
for my $name (@FIELDS) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- accessors are made from one list
    no strict 'refs';
    *{$name} = sub { my ($self) = @_; return $self->{$name} };
}
for my $name ( values %CLASS_OF, 'UnknownError', 'LibraryNotFound' ) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install the shared base class
    no strict 'refs';
    @{ __PACKAGE__ . "::${name}::ISA" } = (__PACKAGE__);
}
1;
__END__

=head1 NAME

Math::RiceMath::MaterialsOptical::Error - error classes of the optical materials functions

=head1 DESCRIPTION

Per-call failures stringify to their message. Accessors expose C<status>, C<kind>,
C<kind_name>, C<field>, C<reason>, C<position> and present numeric detail fields.

=cut
