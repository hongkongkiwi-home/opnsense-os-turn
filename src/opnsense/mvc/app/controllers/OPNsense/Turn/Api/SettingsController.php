<?php

/*
 * Copyright (C) 2026 Andy
 * All rights reserved.
 */

namespace OPNsense\Turn\Api;

use OPNsense\Base\ApiMutableModelControllerBase;

class SettingsController extends ApiMutableModelControllerBase
{
    protected static $internalModelName = 'turn';
    protected static $internalModelClass = '\OPNsense\Turn\General';

    public function setAction()
    {
        return $this->setBase("general");
    }

    public function getAction()
    {
        return $this->getBase("general");
    }
}
