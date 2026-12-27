import { readFileSync } from "node:fs";
import { expect, test } from "@playwright/test";
import { WORKSPACE, openShopRequest, selectEnv } from "./helpers";

test("a response saved as an example is written to the request file", async ({ page }) => {
  await page.goto("/");
  await openShopRequest(page, null, "Health");
  await selectEnv(page, "ci");
  const add = page.getByRole("button", { name: "+ From last response" });
  await page.getByRole("tab", { name: /Examples/ }).click();
  await expect(add).toBeDisabled();
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(page.getByRole("region", { name: "Response" })).toContainText("200");
  await add.click();
  await expect(page.getByRole("textbox", { name: "Example name" })).toHaveValue("ok");
  await page.getByRole("button", { name: "+ Example" }).click();
  const second = page.getByRole("textbox", { name: "Example name" }).nth(1);
  await second.fill("down");
  await second.press("Enter");
  await page.getByRole("spinbutton", { name: "Example status down" }).fill("503");
  await page.getByRole("spinbutton", { name: "Example status down" }).press("Tab");
  await expect(page.getByRole("tab", { name: /Examples/ })).toContainText("2");
  await page.getByRole("button", { name: "Save*" }).click();
  await expect(page.getByRole("button", { name: "Save", exact: true })).toBeVisible();
  await expect
    .poll(() => readFileSync(`${WORKSPACE}/shop/health.toml`, "utf8"))
    .toMatch(/\[\[examples\]\]\nname = "ok"[\s\S]*\[\[examples\]\]\nname = "down"\nstatus = 503/);
});
