# Import Sentences

Examples use pseudocode (see `../README.md`). Language forms are in `../technology-guides/languages/`.

## Prefer named, explicit imports over default exports

[SHOULD] Avoid default exports unless they are necessary. It is rare to need something else from the same module together with the default export, and a default export can be imported under any name.

**Not allowed**

```
// cats_service
CatsService = function() -> { create, get_all }
export default CatsService

// another file
import CatsService from "cats_service"
```

**Preferred**

```
// cats_service
export CatsService = function() -> { get_all, create }

// another file
import { CatsService } from "cats_service"
```

Languages without default exports (Go, Rust) already follow this rule.

## Prefer project-rooted paths over relative paths

[SHOULD] When the project has a configured root alias or module path, use it in new code. Migrate older relative imports when you touch that file.

**Not allowed**

```
// alias "@" points to the source root
import { CatsController } from "../../services/cats_controller"
import { CatsService } from "../../services/cats_service"
```

**Preferred**

```
import { CatsController } from "@/services/cats_controller"
import { CatsService } from "@/services/cats_service"
import { CatsModule } from "../../services/cats_module"   // old import, migrate it

// after migrating
import { CatsModule } from "@/services/cats_module"
```

Go (full module path) and Rust (`crate::...`) already work this way.
