import type { ProfileView } from "./browsers/types";
import { Text } from "./parts";
import Glyph from "./rules/Glyph";

export type ProfileMark = Pick<ProfileView, "color" | "initial" | "picture">;

/// A profile's round face: its own picture, or its initial on the colour it has in its browser.
/// Its name is always beside it, or in the label of the button that holds it.
export function ProfileFace({ profile, size }: Readonly<{ profile: ProfileMark; size: number }>) {
  if (profile.picture) {
    return (
      <img
        src={profile.picture}
        alt=""
        width={size}
        height={size}
        className="block shrink-0 rounded-full object-cover"
      />
    );
  }
  return (
    <svg
      viewBox="0 0 24 24"
      width={size}
      height={size}
      aria-hidden="true"
      className="block shrink-0"
    >
      <circle cx="12" cy="12" r="12" fill={profile.color || "var(--mut)"} />
      <text
        x="12"
        y="12"
        dy=".36em"
        textAnchor="middle"
        fontSize="13"
        fontWeight="700"
        fill="white"
      >
        {profile.initial}
      </text>
    </svg>
  );
}

/// A browser's own icon, or a plain window where the system gave none.
export function BrowserIcon({
  src,
  profile,
  size = 20,
}: Readonly<{ src: string | null; profile?: ProfileMark; size?: number }>) {
  return (
    <span className="relative shrink-0">
      {src ? (
        <img src={src} alt="" width={size} height={size} className="block" />
      ) : (
        <Glyph name="window" size={size} tone="mut" />
      )}
      {profile && (
        <span className="absolute -right-1 -bottom-[3px] rounded-full ring-2 ring-card">
          <ProfileFace profile={profile} size={12} />
        </span>
      )}
    </span>
  );
}

/// Where a link opens, drawn the same wherever it is named: «Chrome · Work». A browser that is no
/// longer there keeps its name alone.
export default function DestinationFace({
  label,
  icon,
  profile,
  gone = false,
}: Readonly<{ label: string; icon: string | null; profile?: ProfileMark; gone?: boolean }>) {
  return (
    <span className="flex min-w-0 items-center gap-2">
      {!gone && <BrowserIcon src={icon} profile={profile} />}
      <Text as="span" kind="text" className="min-w-0 truncate">
        {label}
      </Text>
    </span>
  );
}
