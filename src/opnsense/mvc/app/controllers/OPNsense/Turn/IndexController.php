<?php

/*
 * Copyright (C) 2026 Andy
 * All rights reserved.
 */

namespace OPNsense\Turn;

class IndexController extends \OPNsense\Base\IndexController
{
    public function indexAction()
    {
        $this->view->generalForm = $this->getForm("general");
    }
}
