import type { ProfileView } from "./browsers/types";
import { Text } from "./parts";
import Glyph from "./rules/Glyph";

export type ProfileMark = Pick<ProfileView, "color" | "initial" | "picture">;

const CORNER = "absolute -right-1 -bottom-[3px] size-3 rounded-full ring-2 ring-card";

/// On the corner of the browser's icon, as the picker draws it. Its name is always beside it.
function Mark({ profile }: Readonly<{ profile: ProfileMark }>) {
  if (profile.picture) return <img src={profile.picture} alt="" className={CORNER} />;
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true" className={CORNER}>
      <circle cx="12" cy="12" r="12" fill={profile.color || "var(--mut)"} />
      <text
        x="12"
        y="12"
        dy=".36em"
        textAnchor="middle"
        fontSize="14"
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
      {profile && <Mark profile={profile} />}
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
